// ABI storage, native library calls and class dispatch for Graphics/drawbatch.
// Game logic lives in ../src/graphics/drawbatch.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: drawbatch.cpp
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
#include "drawbatch.h"

#include <Graphics/textures.h>
#include <Graphics/shaders.h>
#include <Graphics/graphics.h>
#include <Graphics/camera.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Internal/timer.h>
#include <Main/scenegraph.h>

extern SceneLight *primary_light;
extern Timer game_timer;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------


namespace { namespace check_DRAW_BATCH_UNIFORMS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, uniforms)==1056, "Check DRAW_BATCH_UNIFORMS offset"); } }
namespace { namespace check_UNIFORM_NAME { using lc_type=Uniform; static_assert(__builtin_offsetof(lc_type, name)==8, "Check UNIFORM_NAME offset"); } }
namespace { namespace check_UNIFORM_TYPE { using lc_type=Uniform; static_assert(__builtin_offsetof(lc_type, type)==0, "Check UNIFORM_TYPE offset"); } }
namespace { namespace check_UNIFORM_DATA { using lc_type=Uniform; static_assert(__builtin_offsetof(lc_type, data)==40, "Check UNIFORM_DATA offset"); } }
namespace { namespace check_DRAW_BATCH_VISIBLE { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, visible)==0, "Check DRAW_BATCH_VISIBLE offset"); } }
namespace { namespace check_DRAW_BATCH_NO_VBO { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, no_vbo)==1, "Check DRAW_BATCH_NO_VBO offset"); } }
namespace { namespace check_DRAW_BATCH_SHADOW_OFFSET { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shadow_offset)==4, "Check DRAW_BATCH_SHADOW_OFFSET offset"); } }
namespace { namespace check_DRAW_BATCH_COLOR { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, color)==20, "Check DRAW_BATCH_COLOR offset"); } }
namespace { namespace check_DRAW_BATCH_NORMALS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, normals)==40, "Check DRAW_BATCH_NORMALS offset"); } }
namespace { namespace check_DRAW_BATCH_VERTICES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vertices)==64, "Check DRAW_BATCH_VERTICES offset"); } }
namespace { namespace check_DRAW_BATCH_TEX_COORDS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, tex_coords)==88, "Check DRAW_BATCH_TEX_COORDS offset"); } }
namespace { namespace check_DRAW_BATCH_FACES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, faces)==312, "Check DRAW_BATCH_FACES offset"); } }
namespace { namespace check_DRAW_BATCH_VBO_NORMALS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vbo_normals)==344, "Check DRAW_BATCH_VBO_NORMALS offset"); } }
namespace { namespace check_DRAW_BATCH_VBO_VERTICES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vbo_vertices)==360, "Check DRAW_BATCH_VBO_VERTICES offset"); } }
namespace { namespace check_DRAW_BATCH_VBO_TEX_COORDS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vbo_tex_coords)==376, "Check DRAW_BATCH_VBO_TEX_COORDS offset"); } }
namespace { namespace check_DRAW_BATCH_VBO_FACES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vbo_faces)==504, "Check DRAW_BATCH_VBO_FACES offset"); } }
namespace { namespace check_DRAW_BATCH_BOUNDING_SPHERE_CENTER { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, bounding_sphere_center)==520, "Check DRAW_BATCH_BOUNDING_SPHERE_CENTER offset"); } }
namespace { namespace check_DRAW_BATCH_NORMAL_PTR { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, normal_ptr)==536, "Check DRAW_BATCH_NORMAL_PTR offset"); } }
namespace { namespace check_DRAW_BATCH_VERTEX_PTR { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, vertex_ptr)==544, "Check DRAW_BATCH_VERTEX_PTR offset"); } }
namespace { namespace check_DRAW_BATCH_FACE_PTR { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, face_ptr)==616, "Check DRAW_BATCH_FACE_PTR offset"); } }
namespace { namespace check_DRAW_BATCH_NUM_FACE_IDS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, num_face_ids)==624, "Check DRAW_BATCH_NUM_FACE_IDS offset"); } }
namespace { namespace check_DRAW_BATCH_DRAW_TIMES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, draw_times)==628, "Check DRAW_BATCH_DRAW_TIMES offset"); } }
namespace { namespace check_DRAW_BATCH_ADDED_BATCHES { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, added_batches)==632, "Check DRAW_BATCH_ADDED_BATCHES offset"); } }
namespace { namespace check_DRAW_BATCH_USE_CAM_POS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_cam_pos)==656, "Check DRAW_BATCH_USE_CAM_POS offset"); } }
namespace { namespace check_DRAW_BATCH_USE_TIME { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_time)==657, "Check DRAW_BATCH_USE_TIME offset"); } }
namespace { namespace check_DRAW_BATCH_USE_LIGHT { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_light)==658, "Check DRAW_BATCH_USE_LIGHT offset"); } }
namespace { namespace check_DRAW_BATCH_TRANSPARENT { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, transparent)==659, "Check DRAW_BATCH_TRANSPARENT offset"); } }
namespace { namespace check_DRAW_BATCH_GL_STATE { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, gl_state)==660, "Check DRAW_BATCH_GL_STATE offset"); } }
namespace { namespace check_DRAW_BATCH_SHADOW_PROJ_MATRIX { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shadow_proj_matrix)==680, "Check DRAW_BATCH_SHADOW_PROJ_MATRIX offset"); } }
namespace { namespace check_DRAW_BATCH_SHADOW_VIEW_MATRIX { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shadow_view_matrix)==744, "Check DRAW_BATCH_SHADOW_VIEW_MATRIX offset"); } }
namespace { namespace check_DRAW_BATCH_DEPTH_FUNC { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, depth_func)==808, "Check DRAW_BATCH_DEPTH_FUNC offset"); } }
namespace { namespace check_DRAW_BATCH_POLYGON_OFFSET { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, polygon_offset)==812, "Check DRAW_BATCH_POLYGON_OFFSET offset"); } }
namespace { namespace check_DRAW_BATCH_TRANSFORM { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, transform)==816, "Check DRAW_BATCH_TRANSFORM offset"); } }
namespace { namespace check_DRAW_BATCH_INV_TRANSPOSE_TRANSFORM { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, inv_transpose_transform)==880, "Check DRAW_BATCH_INV_TRANSPOSE_TRANSFORM offset"); } }
namespace { namespace check_DRAW_BATCH_SHADER_ID { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shader_id)==916, "Check DRAW_BATCH_SHADER_ID offset"); } }
namespace { namespace check_DRAW_BATCH_TEXTURE_REF { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, texture_ref)==920, "Check DRAW_BATCH_TEXTURE_REF offset"); } }
namespace { namespace check_DRAW_BATCH_TO_DELETE { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, to_delete)==1048, "Check DRAW_BATCH_TO_DELETE offset"); } }
namespace { namespace check_DRAW_BATCH_TEX_COORD_PTR { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, tex_coord_ptr)==552, "Check DRAW_BATCH_TEX_COORD_PTR offset"); } }
namespace { namespace check_DRAW_BATCH_TEX_COORD_ELEMENTS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, tex_coord_elements)==280, "Check DRAW_BATCH_TEX_COORD_ELEMENTS offset"); } }
namespace { namespace check_DRAW_BATCH_USE_VBO_TEXCOORDS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_vbo_texcoords)==336, "Check DRAW_BATCH_USE_VBO_TEXCOORDS offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_UNIFORM_INDIVIDUAL { using lc_type=Uniform; static_assert(__builtin_offsetof(lc_type, individual)==64, "Check UNIFORM_INDIVIDUAL offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, use_sample_alpha_to_coverage)==1496, "Check GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
static_assert(sizeof(primary_light) == 8, "Global layout of primary_light");
static_assert(sizeof(mat3)==36, "Check mat3 destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<AddedBatch>) == 24, "container ABI");
static_assert(sizeof(std::vector<Uniform>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Uniform)==72, "Rust element width");
static_assert(sizeof(DrawBatch::texture_ref) == 32 * sizeof(TextureRef));
