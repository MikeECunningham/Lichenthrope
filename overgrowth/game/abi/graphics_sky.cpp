// ABI storage, native library calls and class dispatch for Graphics/sky.
// Game logic lives in ../src/graphics/sky.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: sky.cpp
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
#include "sky.h"

#include <Graphics/reversez.h>
#include <Graphics/camera.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/cubemap.h>

#include <Internal/common.h>
#include <Internal/timer.h>
#include <Internal/datemodified.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Main/scenegraph.h>
#include <Images/image_export.hpp>
#include <Math/vec3math.h>
#include <Wrappers/glm.h>
#include <Main/engine.h>
#include <Compat/compat.h>

#include <cmath>

extern Timer game_timer;
extern char* global_shader_suffix;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_debug_runtime_disable_sky_draw;

namespace {
const int kSkyBoxRes = 512;      /// Resolution of each skybox face
const int kDiffuseBoxRes = 128;  /// Resolution of blurred skybox faces

struct CubemapPixelCoord {
    int x, y, face;
};

}  // namespace

namespace { namespace check_CUBEMAP_PIXEL_COORD_FACE { using lc_type=CubemapPixelCoord; static_assert(__builtin_offsetof(lc_type, face)==8, "Check CUBEMAP_PIXEL_COORD_FACE offset"); } }
namespace { namespace check_CUBEMAP_PIXEL_COORD_Y { using lc_type=CubemapPixelCoord; static_assert(__builtin_offsetof(lc_type, y)==4, "Check CUBEMAP_PIXEL_COORD_Y offset"); } }
namespace { namespace check_CUBEMAP_PIXEL_COORD_X { using lc_type=CubemapPixelCoord; static_assert(__builtin_offsetof(lc_type, x)==0, "Check CUBEMAP_PIXEL_COORD_X offset"); } }
namespace { namespace check_GRAPHICS_VENDOR { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vendor)==208, "Check GRAPHICS_VENDOR offset"); } }
namespace { namespace check_SKY_SKY_DOME_MODEL { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_dome_model)==96, "Check SKY_SKY_DOME_MODEL offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_SKY_SKY_LAND_MODEL { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_land_model)==800, "Check SKY_SKY_LAND_MODEL offset"); } }
namespace { namespace check_SKY_HORIZON_MODEL { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, horizon_model)==2208, "Check SKY_HORIZON_MODEL offset"); } }
namespace { namespace check_SKY_CUBE_MAP_TEXTURE_REF { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, cube_map_texture_ref)==0, "Check SKY_CUBE_MAP_TEXTURE_REF offset"); } }
namespace { namespace check_SKY_SIMPLE_TEX_3D_FLIPPED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, simple_tex_3d_flipped)==16, "Check SKY_SIMPLE_TEX_3D_FLIPPED offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_SKY_SKY_TEXTURE_REF { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_texture_ref)==64, "Check SKY_SKY_TEXTURE_REF offset"); } }
namespace { namespace check_SKY_SKY_ROTATION { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_rotation)==2976, "Check SKY_SKY_ROTATION offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_SKY_FOG { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, fog)==24, "Check SKY_FOG offset"); } }
namespace { namespace check_SKY_HORIZON_TEXTURE_REF { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, horizon_texture_ref)==80, "Check SKY_HORIZON_TEXTURE_REF offset"); } }
namespace { namespace check_SKY_SPEC_CUBE_MAP_TEXTURE_REF { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, spec_cube_map_texture_ref)==4, "Check SKY_SPEC_CUBE_MAP_TEXTURE_REF offset"); } }
namespace { namespace check_SKY_LOAD_RESOURCES_QUEUED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, load_resources_queued)==57, "Check SKY_LOAD_RESOURCES_QUEUED offset"); } }
namespace { namespace check_SKY_DISPLAYING_YCOCG_SKY { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, displaying_YCOCG_sky)==40, "Check SKY_DISPLAYING_YCOCG_SKY offset"); } }
namespace { namespace check_SCENE_GRAPH_FOG_AMOUNT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, fog_amount)==700, "Check SCENE_GRAPH_FOG_AMOUNT offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_SKY_SKY_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_tint)==2980, "Check SKY_SKY_TINT offset"); } }
namespace { namespace check_SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, original_spec_cube_map_texture_ref)==8, "Check SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_SKY_SKY_BOX_MODEL { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_box_model)==1504, "Check SKY_SKY_BOX_MODEL offset"); } }
namespace { namespace check_SKY_DOME_TEXTURE_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, dome_texture_name)==2912, "Check SKY_DOME_TEXTURE_NAME offset"); } }
namespace { namespace check_SKY_MODIFIED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, modified)==48, "Check SKY_MODIFIED offset"); } }
namespace { namespace check_SKY_LIVE_UPDATED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, live_updated)==3004, "Check SKY_LIVE_UPDATED offset"); } }
namespace { namespace check_SKY_CACHED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, cached)==56, "Check SKY_CACHED offset"); } }
namespace { namespace check_SKY_LIGHTING_CHANGED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, lighting_changed)==41, "Check SKY_LIGHTING_CHANGED offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_SKY_LEVEL_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, level_name)==2944, "Check SKY_LEVEL_NAME offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_SKY_SHADER { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, shader)==32, "Check SKY_SHADER offset"); } }
namespace { namespace check_SKY_SKY_BASE_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_base_tint)==2992, "Check SKY_SKY_BASE_TINT offset"); } }
static_assert(sizeof(g_debug_runtime_disable_sky_draw) == 1, "Global layout of g_debug_runtime_disable_sky_draw");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");
