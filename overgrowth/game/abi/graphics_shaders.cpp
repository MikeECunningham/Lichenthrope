// ABI storage, native library calls and class dispatch for Graphics/shaders.
// Game logic lives in ../src/graphics/shaders.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: shaders.cpp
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
#include <map>
#include <fstream>
#include <Graphics/vboringcontainer.h>
#include <JSON/json.h>
#include "shaders.h"

#include <Graphics/textures.h>
#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_draw.h>
#include <Graphics/Vulkan/vk_programs.h>
#include <Graphics/Vulkan/vk_compile.h>
#include <Graphics/Vulkan/vk_gl.h>

#include <Internal/common.h>
#include <Internal/textfile.h>
#include <Internal/datemodified.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/config.h>

#include <Logging/logdata.h>
#include <Compat/fileio.h>
#include <Utility/assert.h>

#include <string>

#define SHADER_WARNINGS

extern bool g_single_pass_shadow_cascade;

namespace {

namespace PREPROC {
enum Type {
    INCLUDE,
    UNKNOWN,
    PRAGMA,
    VERSION,
    OG_VERSION_MAJOR,
    OG_VERSION_MINOR,
};
}

struct PreprocessorDirective {
    PREPROC::Type type;
    std::string data;
};

// Looks at a line of text and fills *pd with information about the preprocessor directive in that line

}  // namespace

// Return the id of a shader

// Return the id of a shader variable

static void ReflectShadowBlock(Program &program);

// Bind a shader program

// Stop using shaders

// Overgrowth Online (GL 4.6 stage 3.4): `elements` values of `columns` x `rows`
// components into a default-block member, as glUniform* would set a loose uniform
// (a type that doesn't match is ignored, as GL would refuse it)

// The default block's layout, by reflection

// Overgrowth Online (GL 4.6 stage 3.4): config shader_vulkan_glsl names a Vulkan
// build (spirv_build.py) with each program's stages as GLSL 4.60 from SPIRV-Cross;
// a program in it is made from those instead of its source

namespace { namespace check_SHADERS_PROGRAMS { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, programs)==24, "Check SHADERS_PROGRAMS offset"); } }
namespace { namespace check_PROGRAM_GL_PROGRAM { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, gl_program)==0, "Check PROGRAM_GL_PROGRAM offset"); } }
namespace { namespace check_SHADERS_SHADERS { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shaders)==0, "Check SHADERS_SHADERS offset"); } }
namespace { namespace check_PROGRAM_SHADER_IDS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shader_ids)==40, "Check PROGRAM_SHADER_IDS offset"); } }
namespace { namespace check_SHADER_GL_SHADER { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, gl_shader)==0, "Check SHADER_GL_SHADER offset"); } }
namespace { namespace check_PREPROCESSOR_DIRECTIVE_TYPE { using lc_type=PreprocessorDirective; static_assert(__builtin_offsetof(lc_type, type)==0, "Check PREPROCESSOR_DIRECTIVE_TYPE offset"); } }
namespace { namespace check_PREPROCESSOR_DIRECTIVE_DATA { using lc_type=PreprocessorDirective; static_assert(__builtin_offsetof(lc_type, data)==8, "Check PREPROCESSOR_DIRECTIVE_DATA offset"); } }
namespace { namespace check_SHADER_INCLUDE_FILES { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, include_files)==192, "Check SHADER_INCLUDE_FILES offset"); } }
namespace { namespace check_SHADER_INCLUDE_MODIFIED { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, include_modified)==168, "Check SHADER_INCLUDE_MODIFIED offset"); } }
namespace { namespace check_SHADER_USE_TANGENT { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, use_tangent)==121, "Check SHADER_USE_TANGENT offset"); } }
namespace { namespace check_SHADER_TRANSPARENT { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, transparent)==120, "Check SHADER_TRANSPARENT offset"); } }
namespace { namespace check_SHADER_BIND_OUT_COLOR { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, bind_out_color)==122, "Check SHADER_BIND_OUT_COLOR offset"); } }
namespace { namespace check_SHADER_BIND_OUT_VEL { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, bind_out_vel)==123, "Check SHADER_BIND_OUT_VEL offset"); } }
namespace { namespace check_SHADER_DEPTH_ONLY { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, depth_only)==124, "Check SHADER_DEPTH_ONLY offset"); } }
namespace { namespace check_SHADER_PARTICLE { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, particle)==125, "Check SHADER_PARTICLE offset"); } }
namespace { namespace check_SHADER_TEXT { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, text)==72, "Check SHADER_TEXT offset"); } }
namespace { namespace check_SHADER_BLEND_SRC { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, blend_src)==128, "Check SHADER_BLEND_SRC offset"); } }
namespace { namespace check_SHADER_BLEND_DST { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, blend_dst)==132, "Check SHADER_BLEND_DST offset"); } }
namespace { namespace check_SHADER_OG_VERSION_MAJOR { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, og_version_major)==136, "Check SHADER_OG_VERSION_MAJOR offset"); } }
namespace { namespace check_SHADER_OG_VERSION_MINOR { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, og_version_minor)==140, "Check SHADER_OG_VERSION_MINOR offset"); } }
namespace { namespace check_SHADER_NAME { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, name)==8, "Check SHADER_NAME offset"); } }
namespace { namespace check_SHADER_DEFINITIONS { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, definitions)==144, "Check SHADER_DEFINITIONS offset"); } }
namespace { namespace check_SHADERS_SHADER_DIR_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shader_dir_path)==56, "Check SHADERS_SHADER_DIR_PATH offset"); } }
namespace { namespace check_SHADER_MODIFIED { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, modified)==112, "Check SHADER_MODIFIED offset"); } }
namespace { namespace check_SHADER_TYPE { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, type)==104, "Check SHADER_TYPE offset"); } }
namespace { namespace check_SHADER_FULL_NAME { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, full_name)==40, "Check SHADER_FULL_NAME offset"); } }
namespace { namespace check_SHADER_DUMP_NAME { using lc_type=Shader; static_assert(__builtin_offsetof(lc_type, dump_name)==216, "Check SHADER_DUMP_NAME offset"); } }
namespace { namespace check_SHADERS_COMPILE_FAILURES { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, compile_failures)==4200, "Check SHADERS_COMPILE_FAILURES offset"); } }
namespace { namespace check_PROGRAM_UNIFORM_ADDRESS_CACHE { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, uniform_address_cache)==248, "Check PROGRAM_UNIFORM_ADDRESS_CACHE offset"); } }
namespace { namespace check_PROGRAM_SHADOW_DATA { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_data)==120, "Check PROGRAM_SHADOW_DATA offset"); } }
namespace { namespace check_PROGRAM_SHADOW_MEMBER_IDS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_member_ids)==168, "Check PROGRAM_SHADOW_MEMBER_IDS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PROGRAM_UNIFORM_OFFSET_CACHE { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, uniform_offset_cache)==280, "Check PROGRAM_UNIFORM_OFFSET_CACHE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PROGRAM_ATTRIB_ADDRESS_CACHE { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, attrib_address_cache)==312, "Check PROGRAM_ATTRIB_ADDRESS_CACHE offset"); } }
namespace { namespace check_PROGRAM_NAME { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, name)==8, "Check PROGRAM_NAME offset"); } }
namespace { namespace check_PROGRAM_OPTIONAL_SHADERS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, optional_shaders)==112, "Check PROGRAM_OPTIONAL_SHADERS offset"); } }
namespace { namespace check_PROGRAM_OWN_SHADERS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, own_shaders)==224, "Check PROGRAM_OWN_SHADERS offset"); } }
namespace { namespace check_PROGRAM_UNIFORM_VALUE_CACHE { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, uniform_value_cache)==344, "Check PROGRAM_UNIFORM_VALUE_CACHE offset"); } }
namespace { namespace check_PROGRAM_TEX_UNIFORM { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, tex_uniform)==64, "Check PROGRAM_TEX_UNIFORM offset"); } }
namespace { namespace check_PROGRAM_SAMPLER_UNITS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, sampler_units)==88, "Check PROGRAM_SAMPLER_UNITS offset"); } }
namespace { namespace check_PROGRAM_COMMON_SHADER_UNIFORMS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, commonShaderUniforms)==376, "Check PROGRAM_COMMON_SHADER_UNIFORMS offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_SHADERS_CREATE_PROGRAM_WARNING { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, create_program_warning)==4196, "Check SHADERS_CREATE_PROGRAM_WARNING offset"); } }
namespace { namespace check_SHADERS_LEVEL_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, level_path)==88, "Check SHADERS_LEVEL_PATH offset"); } }
namespace { namespace check_PROGRAM_SHADOW_MEMBERS { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_members)==144, "Check PROGRAM_SHADOW_MEMBERS offset"); } }
namespace { namespace check_SHADOW_MEMBER_IS_BOOL { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, is_bool)==20, "Check SHADOW_MEMBER_IS_BOOL offset"); } }
namespace { namespace check_SHADOW_MEMBER_TYPE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, type)==16, "Check SHADOW_MEMBER_TYPE offset"); } }
namespace { namespace check_SHADOW_MEMBER_REFUSED_LOGGED { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, refused_logged)==21, "Check SHADOW_MEMBER_REFUSED_LOGGED offset"); } }
namespace { namespace check_SHADOW_MEMBER_SIZE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, size)==12, "Check SHADOW_MEMBER_SIZE offset"); } }
namespace { namespace check_SHADOW_MEMBER_OFFSET { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, offset)==0, "Check SHADOW_MEMBER_OFFSET offset"); } }
namespace { namespace check_SHADOW_MEMBER_ARRAY_STRIDE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, array_stride)==4, "Check SHADOW_MEMBER_ARRAY_STRIDE offset"); } }
namespace { namespace check_SHADOW_MEMBER_MATRIX_STRIDE { using lc_type=Program::ShadowMember; static_assert(__builtin_offsetof(lc_type, matrix_stride)==8, "Check SHADOW_MEMBER_MATRIX_STRIDE offset"); } }
namespace { namespace check_PROGRAM_SHADOW_DIRTY { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_dirty)==200, "Check PROGRAM_SHADOW_DIRTY offset"); } }
namespace { namespace check_PROGRAM_SHADOW_SENT_FRAME { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_sent_frame)==208, "Check PROGRAM_SHADOW_SENT_FRAME offset"); } }
namespace { namespace check_ALLOCATION_PTR { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, ptr)==8, "Check ALLOCATION_PTR offset"); } }
namespace { namespace check_ALLOCATION_BUFFER { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check ALLOCATION_BUFFER offset"); } }
namespace { namespace check_PROGRAM_SHADOW_SENT_BUFFER { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_sent_buffer)==216, "Check PROGRAM_SHADOW_SENT_BUFFER offset"); } }
namespace { namespace check_ALLOCATION_OFFSET { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check ALLOCATION_OFFSET offset"); } }
namespace { namespace check_PROGRAM_SHADOW_SENT_OFFSET { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, shadow_sent_offset)==220, "Check PROGRAM_SHADOW_SENT_OFFSET offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_SHADER_UNIFORM_TYPE { using lc_type=ShaderUniform; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SHADER_UNIFORM_TYPE offset"); } }
namespace { namespace check_SHADER_UNIFORM_ADDRESS { using lc_type=ShaderUniform; static_assert(__builtin_offsetof(lc_type, address)==40, "Check SHADER_UNIFORM_ADDRESS offset"); } }
namespace { namespace check_SHADER_UNIFORM_CACHED_VALUE { using lc_type=ShaderUniform; static_assert(__builtin_offsetof(lc_type, cachedValue)==48, "Check SHADER_UNIFORM_CACHED_VALUE offset"); } }
static_assert(sizeof(glad_glDetachShader) == 8, "Global layout of glad_glDetachShader");
static_assert(sizeof(glad_glDeleteProgram) == 8, "Global layout of glad_glDeleteProgram");
static_assert(sizeof(glad_glDeleteShader) == 8, "Global layout of glad_glDeleteShader");
static_assert(
    sizeof(PreprocessorDirective)==40 &&
    __builtin_offsetof(PreprocessorDirective,data)==8 &&
    std::is_same<decltype(PreprocessorDirective::data),std::string>::value, "Check PreprocessorDirective destruction");
static_assert(
    sizeof(PreprocessorDirective)==40 &&
    __builtin_offsetof(PreprocessorDirective,data)==8 &&
    sizeof(decltype(PreprocessorDirective::data))==32, "Check preprocessor_directive defaults");
static_assert(sizeof(GLAD_GL_ARB_sample_shading) == 4, "Global layout of GLAD_GL_ARB_sample_shading");
static_assert(sizeof(GLAD_GL_ARB_shader_texture_lod) == 4, "Global layout of GLAD_GL_ARB_shader_texture_lod");
static_assert(
    sizeof(Shader)==248 &&
    __builtin_offsetof(Shader,name)==8 &&
    sizeof(decltype(Shader::name))==32 &&
    __builtin_offsetof(Shader,full_name)==40 &&
    sizeof(decltype(Shader::full_name))==32 &&
    __builtin_offsetof(Shader,text)==72 &&
    sizeof(decltype(Shader::text))==32 &&
    __builtin_offsetof(Shader,dump_name)==216 &&
    sizeof(decltype(Shader::dump_name))==32, "Check shader defaults");
static_assert(sizeof(glad_glCreateShader) == 8, "Global layout of glad_glCreateShader");
static_assert(sizeof(glad_glShaderSource) == 8, "Global layout of glad_glShaderSource");
static_assert(sizeof(glad_glCompileShader) == 8, "Global layout of glad_glCompileShader");
static_assert(sizeof(glad_glGetShaderiv) == 8, "Global layout of glad_glGetShaderiv");
static_assert(sizeof(glad_glGetShaderInfoLog) == 8, "Global layout of glad_glGetShaderInfoLog");
static_assert(sizeof(glad_glGetUniformLocation) == 8, "Global layout of glad_glGetUniformLocation");
static_assert(sizeof(glad_glGetUniformIndices) == 8, "Global layout of glad_glGetUniformIndices");
static_assert(sizeof(glad_glGetActiveUniformsiv) == 8, "Global layout of glad_glGetActiveUniformsiv");
static_assert(sizeof(glad_glGetActiveUniformBlockiv) == 8, "Global layout of glad_glGetActiveUniformBlockiv");
static_assert(sizeof(glad_glGetAttribLocation) == 8, "Global layout of glad_glGetAttribLocation");
static_assert(sizeof(glad_glCreateProgram) == 8, "Global layout of glad_glCreateProgram");
static_assert(sizeof(glad_glAttachShader) == 8, "Global layout of glad_glAttachShader");
static_assert(sizeof(glad_glBindFragDataLocation) == 8, "Global layout of glad_glBindFragDataLocation");
static_assert(sizeof(glad_glLinkProgram) == 8, "Global layout of glad_glLinkProgram");
static_assert(sizeof(glad_glGetProgramiv) == 8, "Global layout of glad_glGetProgramiv");
static_assert(sizeof(glad_glGetProgramInfoLog) == 8, "Global layout of glad_glGetProgramInfoLog");
static_assert(sizeof(glad_glGetActiveUniform) == 8, "Global layout of glad_glGetActiveUniform");
static_assert(sizeof(glad_glProgramUniform1i) == 8, "Global layout of glad_glProgramUniform1i");
static_assert(sizeof(glad_glGetUniformBlockIndex) == 8, "Global layout of glad_glGetUniformBlockIndex");
static_assert(sizeof(glad_glUniformBlockBinding) == 8, "Global layout of glad_glUniformBlockBinding");
static_assert(sizeof(glad_glUniformMatrix4fv) == 8, "Global layout of glad_glUniformMatrix4fv");
static_assert(sizeof(glad_glUniformMatrix3fv) == 8, "Global layout of glad_glUniformMatrix3fv");
static_assert(sizeof(glad_glUseProgram) == 8, "Global layout of glad_glUseProgram");
static_assert(sizeof(glad_glGetActiveUniformBlockName) == 8, "Global layout of glad_glGetActiveUniformBlockName");
static_assert(sizeof(glad_glGetActiveUniformName) == 8, "Global layout of glad_glGetActiveUniformName");
static_assert(sizeof(glad_glUniform3fv) == 8, "Global layout of glad_glUniform3fv");
static_assert(sizeof(glad_glUniform2fv) == 8, "Global layout of glad_glUniform2fv");
static_assert(sizeof(glad_glUniform1f) == 8, "Global layout of glad_glUniform1f");
static_assert(sizeof(glad_glUniform1i) == 8, "Global layout of glad_glUniform1i");
static_assert(sizeof(glad_glUniform4fv) == 8, "Global layout of glad_glUniform4fv");
static_assert(sizeof(glad_glUniform1fv) == 8, "Global layout of glad_glUniform1fv");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Program::ShadowMember>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<long>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Program)==400, "Rust element width");
static_assert(sizeof(Program::ShadowMember)==24, "Rust element width");
static_assert(sizeof(Shader)==248, "Rust element width");
static_assert(sizeof(long) == 8, "Element size for long");
static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");

static_assert(__builtin_offsetof(ShaderUniformType, type) == 0 && sizeof(((ShaderUniformType*)nullptr)->type) == 4, "Check SHADER_UNIFORM_TYPE_VALUE view");

static_assert(sizeof(Shaders) == 4224 && sizeof(Program::ShadowMember) == 24);
