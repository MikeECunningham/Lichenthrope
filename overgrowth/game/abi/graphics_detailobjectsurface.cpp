// ABI storage, native library calls and class dispatch for Graphics/detailobjectsurface.
// Game logic lives in ../src/graphics/detailobjectsurface.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: detailobjectsurface.cpp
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
#include "detailobjectsurface.h"

#include <Internal/timer.h>
#include <Internal/profiler.h>
#include <Internal/common.h>

#include <Graphics/model.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/models.h>
#include <Graphics/sky.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/raytrace.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Physics/bulletworld.h>
#include <Utility/assert.h>
#include <Graphics/lightprobecollection.hpp>
#include <Logging/logdata.h>

#include <random>

#include <algorithm>

namespace {
template <class T> struct DetailSpan {
    const T* data;
    size_t count;
};
struct DetailGeometry {
    DetailSpan<float> positions, normals, uv, uv2;
    DetailSpan<unsigned> faces;
};
struct LichTriangle {
    vec3 positions[3], normals[3];
    vec2 uv[3], uv2[3];
};
struct DetailSettings {
    TriInt cell;
    vec3 origin, center;
    float density, jitter, conform, scale[2], embed[2];
    bool reduced;
};
struct DetailPatch {
    DetailSpan<int> indices;
    DetailSpan<float> area;
    DetailSpan<vec3> positions, normals;
    DetailSpan<vec2> uv;
};
struct DetailView {
    TriInt cell;
    int bounds[6], radius;
    float distance, cull;
};
static_assert(sizeof(TriInt) == 12 && sizeof(mat4) == 64 && sizeof(DetailInstance) == 16);
static_assert(sizeof(LichTriangle) == 120 && sizeof(DetailSettings) == 68 && sizeof(DetailView) == 48);
static_assert(sizeof(BatchVertex) == 64 && offsetof(BatchVertex, tu) == 48);
extern "C" {
float lich_detail_batch(const DetailGeometry&, const float*, size_t, const float*, size_t, BatchVertex*);
void lich_detail_tile(const vec3&, TriInt&);
void lich_detail_areas(const DetailGeometry&, const mat4&, float*);
void lich_detail_patches(const DetailGeometry&, const mat4&, int*, void*,
                         void (*)(void*, const int*, int, const LichTriangle&));
void lich_detail_instances(const DetailSettings&, const DetailPatch&, void*, float (*)(void*, float, float),
                           void (*)(void*, const DetailInstance&, const float*, const vec3&));
void lich_detail_sphere(const mat4*, size_t, vec3&, float&);
void lich_detail_view(const vec3&, float, float, float, const int*, DetailView&);
bool lich_detail_expire(const DetailView&, const TriInt&, float, float);
int lich_detail_range(const DetailView&, const vec3&, const vec3&, float);
}
} // namespace

extern char* global_shader_suffix;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_detail_objects_reduced;
extern bool g_detail_objects_reduced_dirty;
extern Timer game_timer;
extern bool g_debug_runtime_disable_detail_object_surface_draw;
extern bool g_debug_runtime_disable_detail_object_surface_pre_draw;
extern bool g_ubo_batch_multiplier_force_1x;

extern int num_detail_object_draw_calls;

namespace { namespace check_DETAIL_GEOMETRY_POSITIONS { using lc_type=DetailGeometry; static_assert(__builtin_offsetof(lc_type, positions)==0, "Check DETAIL_GEOMETRY_POSITIONS offset"); } }
namespace { namespace check_DETAIL_SPAN_DATA { using lc_type=DetailSpan<float>; static_assert(__builtin_offsetof(lc_type, data)==0, "Check DETAIL_SPAN_DATA offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_DETAIL_SPAN_COUNT { using lc_type=DetailSpan<float>; static_assert(__builtin_offsetof(lc_type, count)==8, "Check DETAIL_SPAN_COUNT offset"); } }
namespace { namespace check_DETAIL_GEOMETRY_NORMALS { using lc_type=DetailGeometry; static_assert(__builtin_offsetof(lc_type, normals)==16, "Check DETAIL_GEOMETRY_NORMALS offset"); } }
namespace { namespace check_MODEL_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, normals)==32, "Check MODEL_NORMALS offset"); } }
namespace { namespace check_DETAIL_GEOMETRY_UV { using lc_type=DetailGeometry; static_assert(__builtin_offsetof(lc_type, uv)==32, "Check DETAIL_GEOMETRY_UV offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_DETAIL_GEOMETRY_UV2 { using lc_type=DetailGeometry; static_assert(__builtin_offsetof(lc_type, uv2)==48, "Check DETAIL_GEOMETRY_UV2 offset"); } }
namespace { namespace check_MODEL_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords2)==152, "Check MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_DETAIL_GEOMETRY_FACES { using lc_type=DetailGeometry; static_assert(__builtin_offsetof(lc_type, faces)==64, "Check DETAIL_GEOMETRY_FACES offset"); } }
namespace { namespace check_DETAIL_SPAN_DATA_2 { using lc_type=DetailSpan<unsigned int>; static_assert(__builtin_offsetof(lc_type, data)==0, "Check DETAIL_SPAN_DATA_2 offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_DETAIL_SPAN_COUNT_2 { using lc_type=DetailSpan<unsigned int>; static_assert(__builtin_offsetof(lc_type, count)==8, "Check DETAIL_SPAN_COUNT_2 offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BASE_MODEL_PTR { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, base_model_ptr)==120, "Check DETAIL_OBJECT_SURFACE_BASE_MODEL_PTR offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_TRIANGLE_AREA { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, triangle_area)==136, "Check DETAIL_OBJECT_SURFACE_TRIANGLE_AREA offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BOUNDING_BOX { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, bounding_box)==192, "Check DETAIL_OBJECT_SURFACE_BOUNDING_BOX offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_PATCHES { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, patches)==160, "Check DETAIL_OBJECT_SURFACE_PATCHES offset"); } }
namespace { namespace check_DO_PATCH_TRIS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, tris)==8, "Check DO_PATCH_TRIS offset"); } }
namespace { namespace check_DO_PATCH_VERTS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, verts)==32, "Check DO_PATCH_VERTS offset"); } }
namespace { namespace check_LICH_TRIANGLE_POSITIONS { using lc_type=LichTriangle; static_assert(__builtin_offsetof(lc_type, positions)==0, "Check LICH_TRIANGLE_POSITIONS offset"); } }
namespace { namespace check_DO_PATCH_NORMALS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, normals)==56, "Check DO_PATCH_NORMALS offset"); } }
namespace { namespace check_LICH_TRIANGLE_NORMALS { using lc_type=LichTriangle; static_assert(__builtin_offsetof(lc_type, normals)==36, "Check LICH_TRIANGLE_NORMALS offset"); } }
namespace { namespace check_DO_PATCH_TEX_COORDS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, tex_coords)==80, "Check DO_PATCH_TEX_COORDS offset"); } }
namespace { namespace check_LICH_TRIANGLE_UV { using lc_type=LichTriangle; static_assert(__builtin_offsetof(lc_type, uv)==72, "Check LICH_TRIANGLE_UV offset"); } }
namespace { namespace check_DO_PATCH_TEX_COORDS2 { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, tex_coords2)==104, "Check DO_PATCH_TEX_COORDS2 offset"); } }
namespace { namespace check_LICH_TRIANGLE_UV2 { using lc_type=LichTriangle; static_assert(__builtin_offsetof(lc_type, uv2)==96, "Check LICH_TRIANGLE_UV2 offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_OFR { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, ofr)==104, "Check DETAIL_OBJECT_SURFACE_OFR offset"); } }
namespace { namespace check_OBJECT_FILE_DOUBLE_SIDED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, double_sided)==737, "Check OBJECT_FILE_DOUBLE_SIDED offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DOUBLE_SIDED { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, double_sided)==1416, "Check DETAIL_OBJECT_SURFACE_DOUBLE_SIDED offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, detail_model_id)==128, "Check DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, draw_detail_instances)==0, "Check DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, draw_detail_instance_transforms)==24, "Check DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS offset"); } }
namespace { namespace check_DETAIL_VIEW_CELL { using lc_type=DetailView; static_assert(__builtin_offsetof(lc_type, cell)==0, "Check DETAIL_VIEW_CELL offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_VIEW_DIST { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, view_dist)==1400, "Check DETAIL_OBJECT_SURFACE_VIEW_DIST offset"); } }
namespace { namespace check_MODEL_BOUNDING_SPHERE_RADIUS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bounding_sphere_radius)==648, "Check MODEL_BOUNDING_SPHERE_RADIUS offset"); } }
namespace { namespace check_DETAIL_VIEW_CULL { using lc_type=DetailView; static_assert(__builtin_offsetof(lc_type, cull)==44, "Check DETAIL_VIEW_CULL offset"); } }
namespace { namespace check_DETAIL_VIEW_BOUNDS { using lc_type=DetailView; static_assert(__builtin_offsetof(lc_type, bounds)==12, "Check DETAIL_VIEW_BOUNDS offset"); } }
namespace { namespace check_TRI_INT_VAL { using lc_type=TriInt; static_assert(__builtin_offsetof(lc_type, val)==0, "Check TRI_INT_VAL offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<TriInt, DOPatch>; static_assert(__builtin_offsetof(lc_type, second)==16, "Check PAIR_SECOND offset"); } }
namespace { namespace check_DO_PATCH_CALCULATED { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, calculated)==0, "Check DO_PATCH_CALCULATED offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<TriInt, DOPatch>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_DO_PATCH_DETAIL_INSTANCES { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, detail_instances)==128, "Check DO_PATCH_DETAIL_INSTANCES offset"); } }
namespace { namespace check_DO_PATCH_SPHERE_CENTER { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, sphere_center)==248, "Check DO_PATCH_SPHERE_CENTER offset"); } }
namespace { namespace check_DO_PATCH_SPHERE_RADIUS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, sphere_radius)==260, "Check DO_PATCH_SPHERE_RADIUS offset"); } }
namespace { namespace check_DO_PATCH_DETAIL_INSTANCE_ORIGINS_X { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, detail_instance_origins_x)==176, "Check DO_PATCH_DETAIL_INSTANCE_ORIGINS_X offset"); } }
namespace { namespace check_DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, detail_instance_origins_y)==200, "Check DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y offset"); } }
namespace { namespace check_DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, detail_instance_origins_z)==224, "Check DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z offset"); } }
namespace { namespace check_DO_PATCH_DETAIL_INSTANCE_TRANSFORMS { using lc_type=DOPatch; static_assert(__builtin_offsetof(lc_type, detail_instance_transforms)==152, "Check DO_PATCH_DETAIL_INSTANCE_TRANSFORMS offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, calculated_patches)==1344, "Check DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES offset"); } }
namespace { namespace check_CALCULATED_PATCH_COORDS { using lc_type=CalculatedPatch; static_assert(__builtin_offsetof(lc_type, coords)==0, "Check CALCULATED_PATCH_COORDS offset"); } }
namespace { namespace check_CALCULATED_PATCH_LAST_USED_TIME { using lc_type=CalculatedPatch; static_assert(__builtin_offsetof(lc_type, last_used_time)==12, "Check CALCULATED_PATCH_LAST_USED_TIME offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BM { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, bm)==48, "Check DETAIL_OBJECT_SURFACE_BM offset"); } }
namespace { namespace check_BATCH_MODEL_CREATED { using lc_type=BatchModel; static_assert(__builtin_offsetof(lc_type, created)==0, "Check BATCH_MODEL_CREATED offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BATCH { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, batch)==216, "Check DETAIL_OBJECT_SURFACE_BATCH offset"); } }
namespace { namespace check_DRAW_BATCH_GL_STATE { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, gl_state)==660, "Check DRAW_BATCH_GL_STATE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_BATCH_MODEL_HEIGHT { using lc_type=BatchModel; static_assert(__builtin_offsetof(lc_type, height)==4, "Check BATCH_MODEL_HEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_OVERBRIGHT { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, overbright)==1404, "Check DETAIL_OBJECT_SURFACE_OVERBRIGHT offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_TINT_WEIGHT { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, tint_weight)==1420, "Check DETAIL_OBJECT_SURFACE_TINT_WEIGHT offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_DRAW_BATCH_SHADER_ID { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shader_id)==916, "Check DRAW_BATCH_SHADER_ID offset"); } }
namespace { namespace check_DRAW_BATCH_USE_CAM_POS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_cam_pos)==656, "Check DRAW_BATCH_USE_CAM_POS offset"); } }
namespace { namespace check_DRAW_BATCH_USE_LIGHT { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_light)==658, "Check DRAW_BATCH_USE_LIGHT offset"); } }
namespace { namespace check_DRAW_BATCH_USE_TIME { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_time)==657, "Check DRAW_BATCH_USE_TIME offset"); } }
namespace { namespace check_OBJECT_FILE_CLAMP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, clamp_texture)==741, "Check OBJECT_FILE_CLAMP_TEXTURE offset"); } }
namespace { namespace check_DRAW_BATCH_TEXTURE_REF { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, texture_ref)==920, "Check DRAW_BATCH_TEXTURE_REF offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map_texture)==768, "Check OBJECT_FILE_COLOR_MAP_TEXTURE offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map_texture)==784, "Check OBJECT_FILE_NORMAL_MAP_TEXTURE offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSLUCENCY_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, translucency_map)==152, "Check OBJECT_FILE_TRANSLUCENCY_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, translucency_map_texture)==800, "Check OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BASE_COLOR_REF { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, base_color_ref)==1296, "Check DETAIL_OBJECT_SURFACE_BASE_COLOR_REF offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, base_normal_ref)==1312, "Check DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF offset"); } }
namespace { namespace check_DRAW_BATCH_TRANSPARENT { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, transparent)==659, "Check DRAW_BATCH_TRANSPARENT offset"); } }
namespace { namespace check_OBJECT_FILE_AVG_COLOR_SRGB { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, avg_color_srgb)==712, "Check OBJECT_FILE_AVG_COLOR_SRGB offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probe_texture_buffer)==136, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_BATCH_MODEL_VBOC { using lc_type=BatchModel; static_assert(__builtin_offsetof(lc_type, vboc)==8, "Check BATCH_MODEL_VBOC offset"); } }
namespace { namespace check_BATCH_MODEL_VBOC_EL { using lc_type=BatchModel; static_assert(__builtin_offsetof(lc_type, vboc_el)==28, "Check BATCH_MODEL_VBOC_EL offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_BATCH_MODEL_INSTANCE_NUM_FACES { using lc_type=BatchModel; static_assert(__builtin_offsetof(lc_type, instance_num_faces)==48, "Check BATCH_MODEL_INSTANCE_NUM_FACES offset"); } }
namespace { namespace check_DETAIL_SETTINGS_CELL { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, cell)==0, "Check DETAIL_SETTINGS_CELL offset"); } }
namespace { namespace check_DETAIL_SETTINGS_ORIGIN { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, origin)==12, "Check DETAIL_SETTINGS_ORIGIN offset"); } }
namespace { namespace check_DETAIL_SETTINGS_CENTER { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, center)==24, "Check DETAIL_SETTINGS_CENTER offset"); } }
namespace { namespace check_MODEL_BOUNDING_SPHERE_ORIGIN { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bounding_sphere_origin)==636, "Check MODEL_BOUNDING_SPHERE_ORIGIN offset"); } }
namespace { namespace check_DETAIL_SETTINGS_DENSITY { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, density)==36, "Check DETAIL_SETTINGS_DENSITY offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DENSITY { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, density)==1376, "Check DETAIL_OBJECT_SURFACE_DENSITY offset"); } }
namespace { namespace check_DETAIL_SETTINGS_JITTER { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, jitter)==40, "Check DETAIL_SETTINGS_JITTER offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_JITTER_DEGREES { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, jitter_degrees)==1408, "Check DETAIL_OBJECT_SURFACE_JITTER_DEGREES offset"); } }
namespace { namespace check_DETAIL_SETTINGS_CONFORM { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, conform)==44, "Check DETAIL_SETTINGS_CONFORM offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_NORMAL_CONFORM { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, normal_conform)==1380, "Check DETAIL_OBJECT_SURFACE_NORMAL_CONFORM offset"); } }
namespace { namespace check_DETAIL_SETTINGS_SCALE { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, scale)==48, "Check DETAIL_SETTINGS_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_MIN_SCALE { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, min_scale)==1392, "Check DETAIL_OBJECT_SURFACE_MIN_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_MAX_SCALE { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, max_scale)==1396, "Check DETAIL_OBJECT_SURFACE_MAX_SCALE offset"); } }
namespace { namespace check_DETAIL_SETTINGS_EMBED { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, embed)==56, "Check DETAIL_SETTINGS_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_MIN_EMBED { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, min_embed)==1384, "Check DETAIL_OBJECT_SURFACE_MIN_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_MAX_EMBED { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, max_embed)==1388, "Check DETAIL_OBJECT_SURFACE_MAX_EMBED offset"); } }
namespace { namespace check_DETAIL_SETTINGS_REDUCED { using lc_type=DetailSettings; static_assert(__builtin_offsetof(lc_type, reduced)==64, "Check DETAIL_SETTINGS_REDUCED offset"); } }
namespace { namespace check_DETAIL_PATCH_INDICES { using lc_type=DetailPatch; static_assert(__builtin_offsetof(lc_type, indices)==0, "Check DETAIL_PATCH_INDICES offset"); } }
namespace { namespace check_DETAIL_SPAN_DATA_3 { using lc_type=DetailSpan<int>; static_assert(__builtin_offsetof(lc_type, data)==0, "Check DETAIL_SPAN_DATA_3 offset"); } }
namespace { namespace check_DETAIL_SPAN_COUNT_3 { using lc_type=DetailSpan<int>; static_assert(__builtin_offsetof(lc_type, count)==8, "Check DETAIL_SPAN_COUNT_3 offset"); } }
namespace { namespace check_DETAIL_PATCH_AREA { using lc_type=DetailPatch; static_assert(__builtin_offsetof(lc_type, area)==16, "Check DETAIL_PATCH_AREA offset"); } }
namespace { namespace check_DETAIL_PATCH_POSITIONS { using lc_type=DetailPatch; static_assert(__builtin_offsetof(lc_type, positions)==32, "Check DETAIL_PATCH_POSITIONS offset"); } }
namespace { namespace check_DETAIL_SPAN_DATA_4 { using lc_type=DetailSpan<vec3>; static_assert(__builtin_offsetof(lc_type, data)==0, "Check DETAIL_SPAN_DATA_4 offset"); } }
namespace { namespace check_DETAIL_SPAN_COUNT_4 { using lc_type=DetailSpan<vec3>; static_assert(__builtin_offsetof(lc_type, count)==8, "Check DETAIL_SPAN_COUNT_4 offset"); } }
namespace { namespace check_DETAIL_PATCH_NORMALS { using lc_type=DetailPatch; static_assert(__builtin_offsetof(lc_type, normals)==48, "Check DETAIL_PATCH_NORMALS offset"); } }
namespace { namespace check_DETAIL_PATCH_UV { using lc_type=DetailPatch; static_assert(__builtin_offsetof(lc_type, uv)==64, "Check DETAIL_PATCH_UV offset"); } }
namespace { namespace check_DETAIL_SPAN_DATA_5 { using lc_type=DetailSpan<vec2>; static_assert(__builtin_offsetof(lc_type, data)==0, "Check DETAIL_SPAN_DATA_5 offset"); } }
namespace { namespace check_DETAIL_SPAN_COUNT_5 { using lc_type=DetailSpan<vec2>; static_assert(__builtin_offsetof(lc_type, count)==8, "Check DETAIL_SPAN_COUNT_5 offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_WEIGHT_MAP { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, weight_map)==1328, "Check DETAIL_OBJECT_SURFACE_WEIGHT_MAP offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_COLLISION_TYPE { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, collision_type)==1412, "Check DETAIL_OBJECT_SURFACE_COLLISION_TYPE offset"); } }
namespace { namespace check_MODEL_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tangents)==56, "Check MODEL_TANGENTS offset"); } }
namespace { namespace check_MODEL_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bitangents)==80, "Check MODEL_BITANGENTS offset"); } }
static_assert(sizeof(g_debug_runtime_disable_detail_object_surface_pre_draw) == 1, "Global layout of g_debug_runtime_disable_detail_object_surface_pre_draw");
static_assert(sizeof(g_detail_objects_reduced_dirty) == 1, "Global layout of g_detail_objects_reduced_dirty");
static_assert(sizeof(g_debug_runtime_disable_detail_object_surface_draw) == 1, "Global layout of g_debug_runtime_disable_detail_object_surface_draw");
static_assert(sizeof(global_shader_suffix) == 8, "Global layout of global_shader_suffix");
static_assert(sizeof(g_simple_shadows) == 1, "Global layout of g_simple_shadows");
static_assert(sizeof(g_level_shadows) == 1, "Global layout of g_level_shadows");
static_assert(sizeof(mat3)==36, "Check mat3 destruction");
static_assert(
    sizeof(UniformRingBuffer)==24 &&
    __builtin_offsetof(UniformRingBuffer,gl_id)==4 &&
    sizeof(decltype(UniformRingBuffer::gl_id))==4 &&
    __builtin_offsetof(UniformRingBuffer,fill_frame)==16 &&
    sizeof(decltype(UniformRingBuffer::fill_frame))==8, "Check uniform_ring_buffer defaults");
static_assert(sizeof(g_ubo_batch_multiplier_force_1x) == 1, "Global layout of g_ubo_batch_multiplier_force_1x");
static_assert(sizeof(num_detail_object_draw_calls) == 4, "Global layout of num_detail_object_draw_calls");
static_assert(sizeof(g_detail_objects_reduced) == 1, "Global layout of g_detail_objects_reduced");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<BatchVertex>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<DetailInstance>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<DetailInstance>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec2>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(BatchVertex)==64, "Rust element width");
static_assert(sizeof(DetailInstance)==16, "Rust element width");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(vec2) == 8, "Element size for vec2");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

static_assert(sizeof(TriInt) == 12 && std::is_trivially_copyable<TriInt>::value, "Rust value assignment");

static_assert(sizeof(CalculatedPatch)==16 && __builtin_offsetof(CalculatedPatch,last_used_time)==12,"patch");

static_assert(sizeof(DetailObjectSurface)==1424 && sizeof(DrawBatch)==1080 && sizeof(AddedBatch)==24 &&
              sizeof(BatchModel)==52, "surface storage");
