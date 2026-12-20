// ABI storage, native library calls and class dispatch for Objects/terrainobject.
// Game logic lives in ../src/objects/terrainobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: terrainobject.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The terrain object is an entity representing some terrain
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
#include "terrainobject.h"

#include <Graphics/camera.h>
#include <Graphics/graphics.h>
#include <Graphics/textures.h>
#include <Graphics/shaders.h>
#include <Graphics/sky.h>
#include <Graphics/raytrace.h>

#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>

#include <Internal/common.h>
#include <Internal/datemodified.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/timer.h>

#include <Main/engine.h>
#include <Main/scenegraph.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Compat/fileio.h>
#include <Math/vec3math.h>
#include <Objects/lightvolume.h>
#include <Wrappers/glm.h>
#include <Utility/compiler_macros.h>

extern bool g_simple_shadows;
extern bool g_level_shadows;
extern char* global_shader_suffix;
extern bool g_no_decals;
extern Timer game_timer;
extern bool g_no_reflection_capture;

extern bool g_debug_runtime_disable_terrain_object_draw_depth_map;
extern bool g_debug_runtime_disable_terrain_object_draw_terrain;
extern bool g_debug_runtime_disable_terrain_object_pre_draw_camera;

// Check for collision with a line

// Draw terrain

bool CheckBoxAgainstPlanes(const vec3& start, const vec3& end,
                           const vec4* cull_planes, int num_cull_planes);



namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tangents)==448, "Check MODEL_VBO_TANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords2)==508, "Check MODEL_VBO_TEX_COORDS2 offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_TERRAIN_OBJECT_BULLET_OBJECT { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==656, "Check TERRAIN_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_TERRAIN_OBJECT_TERRAIN { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, terrain_)==664, "Check TERRAIN_OBJECT_TERRAIN offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SKY_LIVE_UPDATED { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, live_updated)==3004, "Check SKY_LIVE_UPDATED offset"); } }
namespace { namespace check_TERRAIN_BAKED_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, baked_texture_ref)==256, "Check TERRAIN_BAKED_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_DETAIL_OBJECT_SURFACES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_object_surfaces)==136, "Check TERRAIN_DETAIL_OBJECT_SURFACES offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_GRAPHICS_SCREENSHOT_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screenshot_mode)==292, "Check GRAPHICS_SCREENSHOT_MODE offset"); } }
namespace { namespace check_TERRAIN_OBJECT_TERRAIN_INFO { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, terrain_info_)==1296, "Check TERRAIN_OBJECT_TERRAIN_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_MINIMAL { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, minimal)==0, "Check TERRAIN_INFO_MINIMAL offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_TERRAIN_OBJECT_PREVIEW_MODE { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, preview_mode)==648, "Check TERRAIN_OBJECT_PREVIEW_MODE offset"); } }
namespace { namespace check_TERRAIN_OBJECT_GL_STATE { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, gl_state_)==1216, "Check TERRAIN_OBJECT_GL_STATE offset"); } }
namespace { namespace check_TERRAIN_TERRAIN_PATCHES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, terrain_patches)==88, "Check TERRAIN_TERRAIN_PATCHES offset"); } }
namespace { namespace check_TERRAIN_EDGE_TERRAIN_PATCHES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, edge_terrain_patches)==112, "Check TERRAIN_EDGE_TERRAIN_PATCHES offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_TERRAIN_LEVEL_NAME { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, level_name)==480, "Check TERRAIN_LEVEL_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_TERRAIN_OBJECT_SHADER_EXTRA { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, shader_extra)==1264, "Check TERRAIN_OBJECT_SHADER_EXTRA offset"); } }
namespace { namespace check_TERRAIN_INFO_SHADER_EXTRA { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, shader_extra)==136, "Check TERRAIN_INFO_SHADER_EXTRA offset"); } }
namespace { namespace check_TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, added_to_physics_scene_)==1260, "Check TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_TERRAIN_WEIGHT_PERTURB_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, weight_perturb_ref)==240, "Check TERRAIN_WEIGHT_PERTURB_REF offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_MAP_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_map_info)==168, "Check TERRAIN_INFO_DETAIL_MAP_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_WEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, weightmap)==72, "Check TERRAIN_INFO_WEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_HEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, heightmap)==8, "Check TERRAIN_INFO_HEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_MODEL_OVERRIDE { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, model_override)==104, "Check TERRAIN_INFO_MODEL_OVERRIDE offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_OBJECT_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_object_info)==192, "Check TERRAIN_INFO_DETAIL_OBJECT_INFO offset"); } }
namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_OBJECT_TRANSPARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transparent)==226, "Check OBJECT_TRANSPARENT offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_TERRAIN_OBJECT_EDGE_GL_STATE { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, edge_gl_state_)==1236, "Check TERRAIN_OBJECT_EDGE_GL_STATE offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_WEIGHTS { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_weights)==336, "Check TERRAIN_DETAIL_TEXTURE_WEIGHTS offset"); } }
namespace { namespace check_TERRAIN_COLOR_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, color_texture_ref)==224, "Check TERRAIN_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_NORMAL_MAP_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, normal_map_ref)==208, "Check TERRAIN_NORMAL_MAP_REF offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_ref)==280, "Check TERRAIN_DETAIL_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_DETAIL_NORMAL_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_normal_texture_ref)==284, "Check TERRAIN_DETAIL_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_COLOR_SRGB { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_color_srgb)==312, "Check TERRAIN_DETAIL_TEXTURE_COLOR_SRGB offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(std::initializer_list<std::list<Model> *>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::list<Model> *)==8,"braced range stride");

static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");

static_assert(sizeof(TerrainObject) == 1512 && _terrain_type == 11, "Rust TerrainObject");
