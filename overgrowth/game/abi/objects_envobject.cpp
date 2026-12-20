// ABI storage, native library calls and class dispatch for Objects/envobject.
// Game logic lives in ../src/objects/envobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: envobject.cpp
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

#include <Physics/bulletobject.h>
#include <Physics/bulletworld.h>
#include <Physics/physics.h>

#include <Utility/assert.h>
#include <Utility/compiler_macros.h>

#include <Graphics/graphics.h>
#include <Graphics/particles.h>
#include <Graphics/camera.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/models.h>
#include <Graphics/particles.h>
#include <Graphics/sky.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/detailobjectsurface.h>

#include <Objects/movementobject.h>
#include <Objects/riggedobject.h>
#include <Objects/decalobject.h>
#include <Objects/lightvolume.h>
#include <Objects/envobject.h>
#include <Objects/group.h>

#include <Internal/datemodified.h>
#include <Internal/collisiondetection.h>
#include <Internal/timer.h>
#include <Internal/filesystem.h>
#include <Internal/memwrite.h>
#include <Internal/profiler.h>
#include <Internal/common.h>
#include <Internal/config.h>
#include <Internal/message.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <Math/quaternions.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Asset/Asset/material.h>
#include <Asset/Asset/image_sampler.h>
#include <Asset/Asset/averagecolorasset.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Sound/sound.h>
#include <Editors/map_editor.h>
#include <Compat/fileio.h>
#include <Scripting/angelscript/ascontext.h>
#include <Online/online.h>

#include <tinyxml.h>

#include <cmath>
#include <sstream>

#define AVOID_DRAW_INSTANCES_CLEANUP_OVERHEAD

extern Timer game_timer;
extern char* global_shader_suffix;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_simple_water;
extern bool g_no_decals;
const int _shadow_update_delay = 50;
extern bool shadow_cache_dirty;
extern bool g_draw_collision;
extern bool g_no_reflection_capture;
extern bool g_make_invisible_visible;
extern bool g_attrib_envobj_instancing_support;
extern bool g_attrib_envobj_instancing_enabled;
extern bool g_ubo_batch_multiplier_force_1x;

extern bool g_debug_runtime_disable_env_object_draw;
extern bool g_debug_runtime_disable_env_object_draw_depth_map;
extern bool g_debug_runtime_disable_env_object_draw_detail_object_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances_transparent;
extern bool g_debug_runtime_disable_env_object_pre_draw_camera;

extern bool last_ofr_is_valid;
extern std::string last_ofr_shader_name;
extern int last_shader;





const size_t kAttribIdCountVboInstancing = 11;
const size_t kAttribIdCountUboInstancing = 7;
const size_t kAttribIdCountLegacyShader = 6;
// Overgrowth Online (GL 4.6 stage 2.4): the env object vertex format, one binding
// per attribute (the model keeps each in its own buffer); 6-10 are per instance

// The model's buffers and this batch's instance data, into the layout (what
// SetupAttribPointers did with the engine's VAO)

void AfterDrawInstancesImpl();

struct DistanceSorter {
    float distance;
    int id;
};

class DistanceSorterCompare {
   public:
    bool operator()(const DistanceSorter& a, const DistanceSorter& b);
};

void CreatePointCloud(std::vector<vec3>& points, const Model& model, const ImageSamplerRef& image);

void ShortName(const std::string& input, std::string& output);

typedef std::map<std::string, bool> HullExistsCache;

bool DoesHullFileExist(const std::string& hull_path);

// returns true iff an update occured

extern HullCacheMap hull_cache;

namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_OBJECT_LAYERS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_object_layers)==664, "Check OBJECT_FILE_M_DETAIL_OBJECT_LAYERS offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OBJ_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, obj_path)==0, "Check DETAIL_OBJECT_LAYER_OBJ_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_WEIGHT_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, weight_path)==32, "Check DETAIL_OBJECT_LAYER_WEIGHT_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_DENSITY { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, density)==64, "Check DETAIL_OBJECT_LAYER_DENSITY offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_NORMAL_CONFORM { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, normal_conform)==68, "Check DETAIL_OBJECT_LAYER_NORMAL_CONFORM offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_embed)==72, "Check DETAIL_OBJECT_LAYER_MIN_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_TINT_WEIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, tint_weight)==100, "Check DETAIL_OBJECT_LAYER_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_TINT_WEIGHT { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, tint_weight)==1420, "Check DETAIL_OBJECT_SURFACE_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_embed)==76, "Check DETAIL_OBJECT_LAYER_MAX_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_scale)==80, "Check DETAIL_OBJECT_LAYER_MIN_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_scale)==84, "Check DETAIL_OBJECT_LAYER_MAX_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_VIEW_DIST { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, view_dist)==88, "Check DETAIL_OBJECT_LAYER_VIEW_DIST offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_JITTER_DEGREES { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, jitter_degrees)==92, "Check DETAIL_OBJECT_LAYER_JITTER_DEGREES offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OVERBRIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, overbright)==96, "Check DETAIL_OBJECT_LAYER_OVERBRIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_COLLISION_TYPE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, collision_type)==104, "Check DETAIL_OBJECT_LAYER_COLLISION_TYPE offset"); } }
namespace { namespace check_ENV_OBJECT_BULLET_OBJECT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==680, "Check ENV_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_ENV_OBJECT_NO_NAVMESH { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, no_navmesh)==800, "Check ENV_OBJECT_NO_NAVMESH offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_buffer_dirty)==1068, "Check ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY offset"); } }
namespace { namespace check_ENV_OBJECT_CSG_MODIFIED { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, csg_modified_)==1069, "Check ENV_OBJECT_CSG_MODIFIED offset"); } }
namespace { namespace check_ENV_OBJECT_MODEL_ID { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, model_id_)==1072, "Check ENV_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_ENV_OBJECT_ATTACHED { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, attached_)==1080, "Check ENV_OBJECT_ATTACHED offset"); } }
namespace { namespace check_ENV_OBJECT_PLACEHOLDER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, placeholder_)==1088, "Check ENV_OBJECT_PLACEHOLDER offset"); } }
namespace { namespace check_ENV_OBJECT_ADDED_TO_PHYSICS_SCENE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, added_to_physics_scene_)==1076, "Check ENV_OBJECT_ADDED_TO_PHYSICS_SCENE offset"); } }
namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_ENV_OBJECT_OFR_MATERIAL { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr_material)==1264, "Check ENV_OBJECT_OFR_MATERIAL offset"); } }
namespace { namespace check_ENV_OBJECT_DETAIL_OBJECT_SURFACES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, detail_object_surfaces)==1120, "Check ENV_OBJECT_DETAIL_OBJECT_SURFACES offset"); } }
namespace { namespace check_CAMERA_PREV_VIEW_MAT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, prev_view_mat)==596, "Check CAMERA_PREV_VIEW_MAT offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override)==992, "Check ENV_OBJECT_NORMAL_OVERRIDE offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_custom)==1016, "Check ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tangents)==448, "Check MODEL_VBO_TANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_bitangents)==468, "Check MODEL_VBO_BITANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_normals)==428, "Check MODEL_VBO_NORMALS offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_AUX { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_aux)==528, "Check MODEL_VBO_AUX offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_OBJECT_TRANSPARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transparent)==226, "Check OBJECT_TRANSPARENT offset"); } }
namespace { namespace check_ENV_OBJECT_OFR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr)==664, "Check ENV_OBJECT_OFR offset"); } }
namespace { namespace check_OBJECT_FILE_NO_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, no_collision)==740, "Check OBJECT_FILE_NO_COLLISION offset"); } }
namespace { namespace check_OBJECT_FILE_DOUBLE_SIDED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, double_sided)==737, "Check OBJECT_FILE_DOUBLE_SIDED offset"); } }
namespace { namespace check_GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, use_sample_alpha_to_coverage)==1496, "Check GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_ENV_OBJECT_TEXTURE_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, texture_ref_)==808, "Check ENV_OBJECT_TEXTURE_REF offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_TEXTURE_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_texture_ref_)==832, "Check ENV_OBJECT_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, translucency_texture_ref_)==856, "Check ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF offset"); } }
namespace { namespace check_ENV_OBJECT_WEIGHT_MAP_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, weight_map_ref_)==880, "Check ENV_OBJECT_WEIGHT_MAP_REF offset"); } }
namespace { namespace check_ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, detail_texture_color_indices_)==896, "Check ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES offset"); } }
namespace { namespace check_ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, detail_texture_normal_indices_)==920, "Check ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES offset"); } }
namespace { namespace check_ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, detail_texture_color_srgb_)==968, "Check ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_GRAPHICS_POST_EFFECTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_effects)==196, "Check GRAPHICS_POST_EFFECTS offset"); } }
namespace { namespace check_POST_EFFECTS_TEMP_SCREEN_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, temp_screen_tex)==0, "Check POST_EFFECTS_TEMP_SCREEN_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_ENV_OBJECT_PLANT_COMPONENT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, plant_component_)==656, "Check ENV_OBJECT_PLANT_COMPONENT offset"); } }
namespace { namespace check_OBJECT_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scale_)==544, "Check OBJECT_SCALE offset"); } }
namespace { namespace check_OBJECT_TRANSLATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, translation_)==556, "Check OBJECT_TRANSLATION offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_RADIUS { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_radius_)==688, "Check ENV_OBJECT_SPHERE_RADIUS offset"); } }
namespace { namespace check_OBJECT_TRANSFORM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transform_)==416, "Check OBJECT_TRANSFORM offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_CENTER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_center_)==692, "Check ENV_OBJECT_SPHERE_CENTER offset"); } }
namespace { namespace check_MODEL_TEXEL_DENSITY { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, texel_density)==652, "Check MODEL_TEXEL_DENSITY offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_MAP_SCALE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_map_scale)==640, "Check OBJECT_FILE_M_DETAIL_MAP_SCALE offset"); } }
namespace { namespace check_OBJECT_ROTATION_MAT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, rotation_mat_)==480, "Check OBJECT_ROTATION_MAT offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_BUFFER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_buffer)==1064, "Check ENV_OBJECT_NORMAL_OVERRIDE_BUFFER offset"); } }
namespace { namespace check_ENV_OBJECT_DETAIL_TEXTURE_COLOR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, detail_texture_color_)==944, "Check ENV_OBJECT_DETAIL_TEXTURE_COLOR offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_DISTANCE_SORTER_DISTANCE { using lc_type=DistanceSorter; static_assert(__builtin_offsetof(lc_type, distance)==0, "Check DISTANCE_SORTER_DISTANCE offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_DISTANCE_SORTER_ID { using lc_type=DistanceSorter; static_assert(__builtin_offsetof(lc_type, id)==4, "Check DISTANCE_SORTER_ID offset"); } }
namespace { namespace check_OBJECT_FILE_BUSH_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, bush_collision)==742, "Check OBJECT_FILE_BUSH_COLLISION offset"); } }
namespace { namespace check_SCENE_GRAPH_PLANT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, plant_bullet_world_)==33416, "Check SCENE_GRAPH_PLANT_BULLET_WORLD offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, bool>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_MODEL_CENTER_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, center_coords)==392, "Check MODEL_CENTER_COORDS offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSPARENT { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, transparent)==736, "Check OBJECT_FILE_TRANSPARENT offset"); } }
namespace { namespace check_OBJECT_FILE_TERRAIN_FIXED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, terrain_fixed)==738, "Check OBJECT_FILE_TERRAIN_FIXED offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_CENTER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, m_transform_starting_sphere_center)==1200, "Check ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_CENTER offset"); } }
namespace { namespace check_ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_RADIUS { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, m_transform_starting_sphere_radius)==1212, "Check ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_RADIUS offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_ENV_OBJECT_INCOMING_ONLINE_ENV_UPDATE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, incoming_online_env_update)==1096, "Check ENV_OBJECT_INCOMING_ONLINE_ENV_UPDATE offset"); } }
namespace { namespace check_ENV_OBJECT_UPDATE_TRANSFORM { using lc_type=OnlineMessages::EnvObjectUpdate; static_assert(__builtin_offsetof(lc_type, transform)==16, "Check ENV_OBJECT_UPDATE_TRANSFORM offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_SELECTED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selected_)==352, "Check OBJECT_SELECTED offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_OBJECT_FILE_DYNAMIC { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, dynamic)==739, "Check OBJECT_FILE_DYNAMIC offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_)==13192, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_shadow_cache_bounds_)==13216, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, is_calculated)==16, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_ENV_OBJECT_MODSOURCE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, modsource_)==804, "Check ENV_OBJECT_MODSOURCE offset"); } }
namespace { namespace check_OBJECT_FILE_MODSOURCE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, modsource_)==760, "Check OBJECT_FILE_MODSOURCE offset"); } }
namespace { namespace check_OBJECT_FILE_MATERIAL_PATH { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, material_path)==312, "Check OBJECT_FILE_MATERIAL_PATH offset"); } }
namespace { namespace check_OBJECT_FILE_WEIGHT_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, weight_map)==344, "Check OBJECT_FILE_WEIGHT_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_COLOR_MAPS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_color_maps)==568, "Check OBJECT_FILE_M_DETAIL_COLOR_MAPS offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_NORMAL_MAPS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_normal_maps)==592, "Check OBJECT_FILE_M_DETAIL_NORMAL_MAPS offset"); } }
namespace { namespace check_ENV_OBJECT_AVERAGE_COLOR_REFS { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, average_color_refs)==1216, "Check ENV_OBJECT_AVERAGE_COLOR_REFS offset"); } }
namespace { namespace check_OBJECT_FILE_CLAMP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, clamp_texture)==741, "Check OBJECT_FILE_CLAMP_TEXTURE offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map)==88, "Check OBJECT_FILE_COLOR_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map)==120, "Check OBJECT_FILE_NORMAL_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSLUCENCY_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, translucency_map)==152, "Check OBJECT_FILE_TRANSLUCENCY_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_WIND_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, wind_map)==216, "Check OBJECT_FILE_WIND_MAP offset"); } }
namespace { namespace check_ENV_OBJECT_BASE_COLOR_TINT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, base_color_tint)==1176, "Check ENV_OBJECT_BASE_COLOR_TINT offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_TINT { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_tint)==748, "Check OBJECT_FILE_COLOR_TINT offset"); } }
namespace { namespace check_ENV_OBJECT_WINDING_FLIP { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, winding_flip)==1077, "Check ENV_OBJECT_WINDING_FLIP offset"); } }
namespace { namespace check_OBJECT_FILE_LABEL { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, label)==280, "Check OBJECT_FILE_LABEL offset"); } }
namespace { namespace check_ENV_OBJECT_COLOR_TINT_COMPONENT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==1144, "Check ENV_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, HullCache>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_HULL_CACHE_VERTS { using lc_type=HullCache; static_assert(__builtin_offsetof(lc_type, verts)==24, "Check HULL_CACHE_VERTS offset"); } }
namespace { namespace check_HULL_CACHE_FACES { using lc_type=HullCache; static_assert(__builtin_offsetof(lc_type, faces)==48, "Check HULL_CACHE_FACES offset"); } }
namespace { namespace check_HULL_CACHE_POINT_CLOUD { using lc_type=HullCache; static_assert(__builtin_offsetof(lc_type, point_cloud)==0, "Check HULL_CACHE_POINT_CLOUD offset"); } }
namespace { namespace check_PLANT_COMPONENT_ANGLE { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, angle)==4, "Check PLANT_COMPONENT_ANGLE offset"); } }
namespace { namespace check_PLANT_COMPONENT_ANG_VEL { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, ang_vel)==16, "Check PLANT_COMPONENT_ANG_VEL offset"); } }
namespace { namespace check_PLANT_COMPONENT_PLANT_SHAKE { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, plant_shake)==0, "Check PLANT_COMPONENT_PLANT_SHAKE offset"); } }
namespace { namespace check_PLANT_COMPONENT_PIVOT { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, pivot)==28, "Check PLANT_COMPONENT_PIVOT offset"); } }
namespace { namespace check_PLANT_COMPONENT_WAS_ACTIVE { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, was_active)==40, "Check PLANT_COMPONENT_WAS_ACTIVE offset"); } }
namespace { namespace check_PLANT_COMPONENT_NEEDS_SET_INACTIVE { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, needs_set_inactive)==41, "Check PLANT_COMPONENT_NEEDS_SET_INACTIVE offset"); } }
namespace { namespace check_PLANT_COMPONENT_HULL_CACHE { using lc_type=PlantComponent; static_assert(__builtin_offsetof(lc_type, hull_cache)==48, "Check PLANT_COMPONENT_HULL_CACHE offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_BOX_CENTER { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, center)==0, "Check BOX_CENTER offset"); } }
namespace { namespace check_ENV_OBJECT_CACHED_COMBINED_TINT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, cached_combined_tint_)==1188, "Check ENV_OBJECT_CACHED_COMBINED_TINT offset"); } }
namespace { namespace check_ENV_OBJECT_LEDGE_LINES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ledge_lines)==1040, "Check ENV_OBJECT_LEDGE_LINES offset"); } }
static_assert(sizeof(last_shader) == 4, "Global layout of last_shader");
static_assert(sizeof(last_ofr_shader_name) == 32, "Global layout of last_ofr_shader_name");
static_assert(
    sizeof(UniformRingBuffer)==24 &&
    __builtin_offsetof(UniformRingBuffer,gl_id)==4 &&
    sizeof(decltype(UniformRingBuffer::gl_id))==4 &&
    __builtin_offsetof(UniformRingBuffer,fill_frame)==16 &&
    sizeof(decltype(UniformRingBuffer::fill_frame))==8, "Check uniform_ring_buffer defaults");
static_assert(sizeof(PlantComponent)==56 && alignof(PlantComponent)<=alignof(long double), "Check PlantComponent allocation");
static_assert(sizeof(hull_cache) == 48, "Global layout of hull_cache");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<DetailObjectSurface *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<DistanceSorter>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec4>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(DetailObjectSurface *) == 8, "Element size for DetailObjectSurface *");
static_assert(sizeof(DistanceSorter)==8, "Rust element width");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(vec4) == 16, "Element size for vec4");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, bool>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, bool>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, bool>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(HullCache)==72,"Engine record layout");

static_assert(sizeof(std::unique_ptr<PlantComponent>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");
static_assert(sizeof(vec4) == 16 && sizeof(vec3) == 12, "Rust xyz assignment");

static_assert(sizeof(EnvObject) == 1328 && _env_object == 20, "Rust EnvObject");

static_assert(__builtin_offsetof(EnvObject,ambient_cube_ref_)==704 &&
              __builtin_offsetof(EnvObject,network_time_interpolator)==1280 &&
              __builtin_offsetof(EnvObject,modsource_)==804 &&
              sizeof(TimeInterpolator)==48, "environment object inputs");
