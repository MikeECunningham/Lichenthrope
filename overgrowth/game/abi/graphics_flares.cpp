// ABI storage, native library calls and class dispatch for Graphics/flares.
// Game logic lives in ../src/graphics/flares.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: flares.cpp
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
#include "flares.h"

#include <Graphics/reversez.h>
#include <Graphics/shaders.h>
#include <Graphics/graphics.h>
#include <Graphics/camera.h>

#include <Math/vec4.h>
#include <Math/mat4.h>
#include <Math/vec3math.h>

#include <Internal/timer.h>
#include <Internal/profiler.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Main/engine.h>
#include <Main/scenegraph.h>

#include <Physics/bulletworld.h>
#include <Wrappers/glm.h>

#include <opengl.h>

#include <cassert>

extern Timer game_timer;

static const int _occlusion_size = 5;

extern bool g_perform_occlusion_query;
extern bool g_debug_runtime_disable_flares_draw;


// Overgrowth Online (DLSS): the post effects' pixels per scene pixel (1 without an upscaler)

const float _jitter = 0.0f;
const float _visible_inertia = 0.6f;

namespace { namespace check_FLARES_FLARES { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flares)==8, "Check FLARES_FLARES offset"); } }
namespace { namespace check_FLARES_VERT_VBO { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, vert_vbo)==32, "Check FLARES_VERT_VBO offset"); } }
namespace { namespace check_FLARES_INDEX_VBO { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, index_vbo)==52, "Check FLARES_INDEX_VBO offset"); } }
namespace { namespace check_FLARES_ANIMATION { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, animation)==72, "Check FLARES_ANIMATION offset"); } }
namespace { namespace check_FLARES_GL_STATE { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, gl_state)==84, "Check FLARES_GL_STATE offset"); } }
namespace { namespace check_FLARES_SHADER { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, shader)==112, "Check FLARES_SHADER offset"); } }
namespace { namespace check_FLARES_FLARE_TEXTURE_MATTE { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flare_texture_matte)==120, "Check FLARES_FLARE_TEXTURE_MATTE offset"); } }
namespace { namespace check_FLARES_FLARE_TEXTURE_STREAKS { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flare_texture_streaks)==136, "Check FLARES_FLARE_TEXTURE_STREAKS offset"); } }
namespace { namespace check_FLARES_FLARE_TEXTURE_BLUR1 { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flare_texture_blur1)==152, "Check FLARES_FLARE_TEXTURE_BLUR1 offset"); } }
namespace { namespace check_FLARES_FLARE_TEXTURE_BLUR2 { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flare_texture_blur2)==168, "Check FLARES_FLARE_TEXTURE_BLUR2 offset"); } }
namespace { namespace check_FLARES_FLARE_TEXTURE_COLOR { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flare_texture_color)==184, "Check FLARES_FLARE_TEXTURE_COLOR offset"); } }
namespace { namespace check_FLARES_OLD_ANGLE { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, old_angle)==76, "Check FLARES_OLD_ANGLE offset"); } }
namespace { namespace check_FLARES_NEW_ANGLE { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, new_angle)==80, "Check FLARES_NEW_ANGLE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_FLARES_SHADER_ID { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, shader_id)==104, "Check FLARES_SHADER_ID offset"); } }
namespace { namespace check_GRAPHICS_SCENE_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_dims)==1440, "Check GRAPHICS_SCENE_DIMS offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_FLARE_TEX_OPAC { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, tex_opac)==80, "Check FLARE_TEX_OPAC offset"); } }
namespace { namespace check_FLARE_VISIBLE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, visible)==60, "Check FLARE_VISIBLE offset"); } }
namespace { namespace check_FLARE_SLOW_VISIBLE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, slow_visible)==64, "Check FLARE_SLOW_VISIBLE offset"); } }
namespace { namespace check_FLARE_DISTANT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, distant)==56, "Check FLARE_DISTANT offset"); } }
namespace { namespace check_FLARE_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, position)==24, "Check FLARE_POSITION offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_FLARE_OLD_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, old_position)==36, "Check FLARE_OLD_POSITION offset"); } }
namespace { namespace check_FLARE_SIZE_MULT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, size_mult)==92, "Check FLARE_SIZE_MULT offset"); } }
namespace { namespace check_GRAPHICS_HDR_WHITE_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_white_point)==988, "Check GRAPHICS_HDR_WHITE_POINT offset"); } }
namespace { namespace check_FLARE_BRIGHTNESS { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, brightness)==48, "Check FLARE_BRIGHTNESS offset"); } }
namespace { namespace check_FLARE_COLOR { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, color)==68, "Check FLARE_COLOR offset"); } }
namespace { namespace check_FLARE_QUERY { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, query)==0, "Check FLARE_QUERY offset"); } }
namespace { namespace check_OCC_QUERY_CREATED { using lc_type=OccQuery; static_assert(__builtin_offsetof(lc_type, created)==1, "Check OCC_QUERY_CREATED offset"); } }
namespace { namespace check_OCC_QUERY_ID { using lc_type=OccQuery; static_assert(__builtin_offsetof(lc_type, id)==4, "Check OCC_QUERY_ID offset"); } }
namespace { namespace check_OCC_QUERY_STARTED { using lc_type=OccQuery; static_assert(__builtin_offsetof(lc_type, started)==0, "Check OCC_QUERY_STARTED offset"); } }
namespace { namespace check_FLARE_VISIBLE_MULT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, visible_mult)==96, "Check FLARE_VISIBLE_MULT offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_FLARE_DIFFUSE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, diffuse)==52, "Check FLARE_DIFFUSE offset"); } }
static_assert(sizeof(g_perform_occlusion_query) == 1, "Global layout of g_perform_occlusion_query");
static_assert(sizeof(g_debug_runtime_disable_flares_draw) == 1, "Global layout of g_debug_runtime_disable_flares_draw");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Flare *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<Flare *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Flare *) == 8, "Element size for Flare *");
static_assert(sizeof(OccQuery)==8, "Rust element width");

static_assert(sizeof(Flares)==200,"Rust Flares");

static_assert(sizeof(Flare)==104 && __builtin_offsetof(Flare, query)==0,"Flare storage");
