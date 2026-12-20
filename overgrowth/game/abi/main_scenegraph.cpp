// ABI storage, native library calls and class dispatch for Main/scenegraph.
// Game logic lives in ../src/main/scenegraph.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: scenegraph.cpp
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
#include "scenegraph.h"

#include <Graphics/decaltextures.h>
#include <Graphics/decal_cluster_bounds.h>
static_assert(sizeof(Box)==24 && offsetof(Box,center)==0 && offsetof(Box,dims)==12 &&
              sizeof(mat4)==64 && offsetof(mat4,entries)==0 &&
              sizeof(DecalClusterBounds::Bounds)==24 && sizeof(DecalClusterBounds::Grid)==24 &&
              static_cast<int>(DecalClusterBounds::Result::InvalidGrid)==6, "cluster bounds ABI");
#include <Graphics/flares.h>
#include <Graphics/graphics.h>
#include <Graphics/raytrace.h>
#include <Graphics/temporal.h>
#include <Graphics/models.h>
#include <Graphics/sky.h>
#include <Graphics/shaders.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/particles.h>
#include <Graphics/geometry.h>

#include <Objects/envobject.h>
#include <Objects/cameraobject.h>
#include <Objects/terrainobject.h>
#include <Objects/decalobject.h>
#include <Objects/hotspot.h>
#include <Objects/group.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Objects/navmeshhintobject.h>
#include <Objects/navmeshregionobject.h>
#include <Objects/navmeshconnectionobject.h>
#include <Objects/lightvolume.h>
#include <Objects/reflectioncaptureobject.h>

#include <Physics/bulletworld.h>
#include <Physics/bulletcollision.h>
#include <Physics/bulletobject.h>
#include <Physics/physics.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Internal/snprintf.h>
#include <Internal/common.h>
#include <Internal/profiler.h>
#include <Internal/config.h>
#include <Threading/job_system.h>
#include <Internal/timer.h>

extern Timer game_timer;

#include <Editors/map_editor.h>
#include <Editors/actors_editor.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Main/engine.h>
#include <Internal/stopwatch.h>
#include <Compat/fileio.h>
#include <AI/navmesh.h>
#include <Logging/logdata.h>
#include <UserInput/input.h>
#include <Sound/sound.h>
#include <Game/level.h>
#include <Online/online.h>
#include <Utility/assert.h>
#include <GUI/gui.h>

#include <SDL.h>

#include <cassert>
#include <algorithm>
#include <cstring>
#include <chrono>
#include <array>
#include <limits>
#include <unordered_set>

extern const bool kUseShadowCache;
static const bool _draw_collision_shapes = false;

extern bool g_draw_vr;
extern bool g_simple_water;
extern bool g_disable_fog;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_albedo_only;
extern bool g_no_reflection_capture;
extern bool g_no_detailmaps;
extern bool g_no_decals;
extern bool g_no_decal_elements;
extern bool g_character_decals_enabled;
extern bool g_attrib_envobj_instancing_support;
extern bool g_attrib_envobj_instancing_enabled;
extern bool g_ubo_batch_multiplier_force_1x;

const int kGlobalShaderSuffixLen = 1024;

extern bool g_debug_runtime_disable_scene_graph_draw;
extern bool g_debug_runtime_disable_scene_graph_draw_depth_map;
extern bool g_debug_runtime_disable_scene_graph_prepare_lights_and_decals;


using std::max;
using std::min;

// These MUST match shader EXACTLY, be careful when changing them

// This is ClusterInfo in the shader
struct ShaderClusterInfo {
    unsigned int grid_size[3];
    unsigned int num_decals;
    unsigned int num_lights;
    unsigned int light_cluster_data_offset;
    unsigned int light_data_offset;
    unsigned int cluster_width;
    float inv_proj_mat[16];
    float viewport[4];
    float z_near;
    float z_mult;
    float pad3;
    float pad4;
};


// This is in decal data texture buffer
// must be floats only and divisible by 4
struct ShaderDecal {
    float decal_scale[3];
    float decal_spawn_time;
    float decal_rotation[4];  // quaternion
    float decal_position[3];
    float decal_pad1;
    float decal_tint[4];
    float decal_uv[4];
    float decal_normal[4];
};

// This is PointLightData in the shader
// also must be floats only and divisible by 4
struct ShaderLight {
    float pos[3];
    float radius;
    float color[3];
    float padding;
};

struct DetailObjectSurfaceDrawCall {
    EnvObject* draw_owner;
    EnvObject** instance_array;
    int num_instances;
};

#define NUM_GRID_COMPONENTS 2


//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

static_assert(sizeof(std::vector<EnvObject*>*)==8, "Check mesh_draw_entries storage");

extern VBOContainer quad_vert_vbo;
extern VBOContainer quad_index_vbo;

extern bool last_ofr_is_valid;

// Draw all objects

// Update all objects
// SceneGraph::Update bindings. Copyright 2022 Wolfire Games LLC, Apache-2.0.
extern "C" bool lich_fixed_simulation();

static_assert(sizeof(ShadowCacheObjectLightBounds) == 20 &&
              std::is_trivially_copyable<ShadowCacheObjectLightBounds>::value,
              "Scene index storage changed");

// Adapted from https://fgiesen.wordpress.com/2013/02/08/triangle-rasterization-in-practice/
float orient2d(const float* a, const float* b, const float* c);

#define COUNT_BITS 24u
#define COUNT_MASK ((1u << (32u - COUNT_BITS)) - 1u)
#define INDEX_MASK ((1u << (COUNT_BITS)) - 1u)

uint32_t SetCount(uint32_t val, uint32_t count);

uint32_t SetIndex(uint32_t val, uint32_t index);

// - z_near + 1.0f = minimum of 1.0, log of that = 0.0f
// z_mult already contains num_z_clusters
float ZCLUSTERFUNC(float val, float z_near, float z_mult);

namespace {
}

// TODO: make a version that only clears the dynamic cubemaps.

namespace {
    struct Limit { std::chrono::steady_clock::time_point next; unsigned suppressed = 0; };
}

namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_light_collection)==584, "Check SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_SCENE_GRAPH_SUB_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sub_cubemaps)==672, "Check SCENE_GRAPH_SUB_CUBEMAPS offset"); } }
namespace { namespace check_SCENE_GRAPH_REFLECTION_DATA_LOADED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, reflection_data_loaded)==697, "Check SCENE_GRAPH_REFLECTION_DATA_LOADED offset"); } }
namespace { namespace check_SCENE_GRAPH_FOG_AMOUNT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, fog_amount)==700, "Check SCENE_GRAPH_FOG_AMOUNT offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_SCENE_GRAPH_INFREQ_UPDATE_INDEX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, infreq_update_index)==708, "Check SCENE_GRAPH_INFREQ_UPDATE_INDEX offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_has_been_previously_saved_)==4820, "Check SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_VISIBLE_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_visible_name_)==4856, "Check SCENE_GRAPH_LEVEL_VISIBLE_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_visible_description_)==4888, "Check SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION offset"); } }
namespace { namespace check_SCENE_GRAPH_NUM_UPDATE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, num_update_objects)==13112, "Check SCENE_GRAPH_NUM_UPDATE_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_COLLIDE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, collide_objects_)==13144, "Check SCENE_GRAPH_COLLIDE_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_objects_)==13168, "Check SCENE_GRAPH_VISIBLE_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_)==13192, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_shadow_cache_bounds_)==13216, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_mesh_indices_)==13240, "Check SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_objects_)==13264, "Check SCENE_GRAPH_TERRAIN_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_objects_shadow_cache_bounds_)==13288, "Check SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_objects_)==13312, "Check SCENE_GRAPH_DECAL_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_POSING { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, posing_)==13360, "Check SCENE_GRAPH_POSING offset"); } }
namespace { namespace check_SCENE_GRAPH_TWISTING { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, twisting_)==13384, "Check SCENE_GRAPH_TWISTING offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_SCENE_GRAPH_NAVMESH_HINTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, navmesh_hints_)==13456, "Check SCENE_GRAPH_NAVMESH_HINTS offset"); } }
namespace { namespace check_SCENE_GRAPH_NAVMESH_CONNECTIONS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, navmesh_connections_)==13480, "Check SCENE_GRAPH_NAVMESH_CONNECTIONS offset"); } }
namespace { namespace check_SCENE_GRAPH_PATH_POINTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, path_points_)==13504, "Check SCENE_GRAPH_PATH_POINTS offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECT_IDS_TO_DELETE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, object_ids_to_delete)==13552, "Check SCENE_GRAPH_OBJECT_IDS_TO_DELETE offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS_MODIFIED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_modified_)==13576, "Check SCENE_GRAPH_HOTSPOTS_MODIFIED offset"); } }
namespace { namespace check_SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, destruction_sanity_insert_position)==13584, "Check SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION offset"); } }
namespace { namespace check_SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, destruction_memory_insert_position)==15640, "Check SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION offset"); } }
namespace { namespace check_SCENE_GRAPH_SANITY_LIST { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sanity_list)==32544, "Check SCENE_GRAPH_SANITY_LIST offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTIAL_OBJECT_LOOP_COUNTER { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, partial_object_loop_counter)==33312, "Check SCENE_GRAPH_PARTIAL_OBJECT_LOOP_COUNTER offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_DECALS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_decals)==33320, "Check SCENE_GRAPH_DYNAMIC_DECALS offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_SCENE_GRAPH_PLANT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, plant_bullet_world_)==33416, "Check SCENE_GRAPH_PLANT_BULLET_WORLD offset"); } }
namespace { namespace check_SCENE_GRAPH_QUEUED_LEVEL_RESET { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, queued_level_reset_)==33425, "Check SCENE_GRAPH_QUEUED_LEVEL_RESET offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECT_FROM_ID_MAP { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, object_from_id_map_)==33432, "Check SCENE_GRAPH_OBJECT_FROM_ID_MAP offset"); } }
namespace { namespace check_SCENE_GRAPH_NAV_MESH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, nav_mesh_)==33456, "Check SCENE_GRAPH_NAV_MESH offset"); } }
namespace { namespace check_SCENE_GRAPH_NAV_MESH_RENDERER { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, nav_mesh_renderer_)==33464, "Check SCENE_GRAPH_NAV_MESH_RENDERER offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_TBO { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_tbo)==33584, "Check SCENE_GRAPH_DECAL_TBO offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_DATA_TEXTURE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_data_texture)==33608, "Check SCENE_GRAPH_DECAL_DATA_TEXTURE offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_CLUSTER_BUFFER { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_cluster_buffer)==33616, "Check SCENE_GRAPH_DECAL_CLUSTER_BUFFER offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_CLUSTER_TEXTURE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_cluster_texture)==33640, "Check SCENE_GRAPH_DECAL_CLUSTER_TEXTURE offset"); } }
namespace { namespace check_SCENE_GRAPH_PRELOAD_SHADERS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, preload_shaders)==33648, "Check SCENE_GRAPH_PRELOAD_SHADERS offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_SIZE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_size)==33696, "Check SCENE_GRAPH_CLUSTER_SIZE offset"); } }
namespace { namespace check_SCENE_GRAPH_NUM_Z_CLUSTERS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, num_z_clusters)==33700, "Check SCENE_GRAPH_NUM_Z_CLUSTERS offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_LIST_HEADS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_list_heads)==33704, "Check SCENE_GRAPH_CLUSTER_LIST_HEADS offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_LIST_CONTENTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_list_contents)==33728, "Check SCENE_GRAPH_CLUSTER_LIST_CONTENTS offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_DECAL_COUNTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_decal_counts)==33752, "Check SCENE_GRAPH_CLUSTER_DECAL_COUNTS offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_GRID_LOOKUP { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_grid_lookup)==33776, "Check SCENE_GRAPH_DECAL_GRID_LOOKUP offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_DECALS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_decals)==33800, "Check SCENE_GRAPH_CLUSTER_DECALS offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_LIGHT_COUNTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_light_counts)==33824, "Check SCENE_GRAPH_CLUSTER_LIGHT_COUNTS offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_GRID_LOOKUP { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_grid_lookup)==33848, "Check SCENE_GRAPH_LIGHT_GRID_LOOKUP offset"); } }
namespace { namespace check_SCENE_GRAPH_CLUSTER_LIGHTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cluster_lights)==33872, "Check SCENE_GRAPH_CLUSTER_LIGHTS offset"); } }
namespace { namespace check_SCENE_GRAPH_DESTRUCTION_SANITY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, destruction_sanity)==13592, "Check SCENE_GRAPH_DESTRUCTION_SANITY offset"); } }
namespace { namespace check_SCENE_GRAPH_DESTRUCTION_MEMORY_IDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, destruction_memory_ids)==15648, "Check SCENE_GRAPH_DESTRUCTION_MEMORY_IDS offset"); } }
namespace { namespace check_SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, destruction_memory_strings)==16160, "Check SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, min_bounds)==0, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_objects_need_sort)==33424, "Check SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT offset"); } }
namespace { namespace check_COLLISION_HIT_WHERE { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_where)==32, "Check COLLISION_HIT_WHERE offset"); } }
namespace { namespace check_COLLISION_HIT_WHAT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_what)==8, "Check COLLISION_HIT_WHAT offset"); } }
namespace { namespace check_COLLISION_HIT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit)==0, "Check COLLISION_HIT offset"); } }
namespace { namespace check_COLLISION_HIT_NORMAL { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_normal)==20, "Check COLLISION_HIT_NORMAL offset"); } }
namespace { namespace check_COLLISION_HIT_HOW { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_how)==16, "Check COLLISION_HIT_HOW offset"); } }
namespace { namespace check_OBJECT_TRANSPARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transparent)==226, "Check OBJECT_TRANSPARENT offset"); } }
namespace { namespace check_ENV_OBJECT_OFR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr)==664, "Check ENV_OBJECT_OFR offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ENV_OBJECT_WINDING_FLIP { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, winding_flip)==1077, "Check ENV_OBJECT_WINDING_FLIP offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probe_texture_buffer)==136, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, use_sample_alpha_to_coverage)==1496, "Check GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_GRAPHICS_SCREENSHOT_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screenshot_mode)==292, "Check GRAPHICS_SCREENSHOT_MODE offset"); } }
namespace { namespace check_RENDER_TARGET_NUM_COLOR { using lc_type=RenderTarget; static_assert(__builtin_offsetof(lc_type, num_color)==96, "Check RENDER_TARGET_NUM_COLOR offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_CENTER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_center_)==692, "Check ENV_OBJECT_SPHERE_CENTER offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_RADIUS { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_radius_)==688, "Check ENV_OBJECT_SPHERE_RADIUS offset"); } }
namespace { namespace check_CAMERA_PREV_VIEW_MAT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, prev_view_mat)==596, "Check CAMERA_PREV_VIEW_MAT offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_DRAWING_SHADOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, drawing_shadow)==1004, "Check GRAPHICS_DRAWING_SHADOW offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DRAW_CALL_DRAW_OWNER { using lc_type=DetailObjectSurfaceDrawCall; static_assert(__builtin_offsetof(lc_type, draw_owner)==0, "Check DETAIL_OBJECT_SURFACE_DRAW_CALL_DRAW_OWNER offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DRAW_CALL_INSTANCE_ARRAY { using lc_type=DetailObjectSurfaceDrawCall; static_assert(__builtin_offsetof(lc_type, instance_array)==8, "Check DETAIL_OBJECT_SURFACE_DRAW_CALL_INSTANCE_ARRAY offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_DRAW_CALL_NUM_INSTANCES { using lc_type=DetailObjectSurfaceDrawCall; static_assert(__builtin_offsetof(lc_type, num_instances)==16, "Check DETAIL_OBJECT_SURFACE_DRAW_CALL_NUM_INSTANCES offset"); } }
namespace { namespace check_OBJECT_FILE_BUSH_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, bush_collision)==742, "Check OBJECT_FILE_BUSH_COLLISION offset"); } }
namespace { namespace check_ENV_OBJECT_PLANT_COMPONENT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, plant_component_)==656, "Check ENV_OBJECT_PLANT_COMPONENT offset"); } }
namespace { namespace check_HULL_CACHE_FACES { using lc_type=HullCache; static_assert(__builtin_offsetof(lc_type, faces)==48, "Check HULL_CACHE_FACES offset"); } }
namespace { namespace check_HULL_CACHE_VERTS { using lc_type=HullCache; static_assert(__builtin_offsetof(lc_type, verts)==24, "Check HULL_CACHE_VERTS offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_framebuffer_exists)==1160, "Check GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_GRAPHICS_POST_SHADER_NAME { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_shader_name)==1464, "Check GRAPHICS_POST_SHADER_NAME offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_POST_EFFECTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_effects)==196, "Check GRAPHICS_POST_EFFECTS offset"); } }
namespace { namespace check_POST_EFFECTS_TEMP_SCREEN_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, temp_screen_tex)==0, "Check POST_EFFECTS_TEMP_SCREEN_TEX offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_OBJECT_EDITOR_VISIBLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_visible)==88, "Check OBJECT_EDITOR_VISIBLE offset"); } }
namespace { namespace check_SCENE_GRAPH_UPDATE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, update_objects_)==4920, "Check SCENE_GRAPH_UPDATE_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animated)==5896, "Check RIGGED_OBJECT_ANIMATED offset"); } }
namespace { namespace check_RIGGED_OBJECT_FIRST_RAGDOLL_FRAME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, first_ragdoll_frame)==2736, "Check RIGGED_OBJECT_FIRST_RAGDOLL_FRAME offset"); } }
namespace { namespace check_OBJECT_WALLTIME_LAST_UPDATE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, walltime_last_update)==140, "Check OBJECT_WALLTIME_LAST_UPDATE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::__detail::_Node_iterator<int, true, false>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date_chunk)==1724, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK offset"); } }
namespace { namespace check_LEVEL_NAV_MESH_PARAMETERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==52, "Check LEVEL_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_OBJECT_FILE_NO_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, no_collision)==740, "Check OBJECT_FILE_NO_COLLISION offset"); } }
namespace { namespace check_ENV_OBJECT_NO_NAVMESH { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, no_navmesh)==800, "Check ENV_OBJECT_NO_NAVMESH offset"); } }
namespace { namespace check_ENV_OBJECT_ATTACHED { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, attached_)==1080, "Check ENV_OBJECT_ATTACHED offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_NAVMESH_CONNECTION_OBJECT_CONNECTIONS { using lc_type=NavmeshConnectionObject; static_assert(__builtin_offsetof(lc_type, connections)==648, "Check NAVMESH_CONNECTION_OBJECT_CONNECTIONS offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, offmesh_connection_id)==4, "Check NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_POLY_AREA { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, poly_area)==8, "Check NAV_MESH_CONNECTION_DATA_POLY_AREA offset"); } }
namespace { namespace check_CONTACT_INFO_CALLBACK_CONTACT_INFO { using lc_type=ContactInfoCallback; static_assert(__builtin_offsetof(lc_type, contact_info)==24, "Check CONTACT_INFO_CALLBACK_CONTACT_INFO offset"); } }
namespace { namespace check_CONTACT_INFO_OBJECT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_CONTACT_INFO_POINT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check CONTACT_INFO_POINT offset"); } }
namespace { namespace check_CONTACT_INFO_TRI { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, tri)==24, "Check CONTACT_INFO_TRI offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_SPHERE_COLLISION_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, position)==4, "Check SPHERE_COLLISION_POSITION offset"); } }
namespace { namespace check_PHYSICS_BONE_BONE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bone)==0, "Check PHYSICS_BONE_BONE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_DECAL_OBJECT_DECAL_FILE_REF { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, decal_file_ref)==704, "Check DECAL_OBJECT_DECAL_FILE_REF offset"); } }
namespace { namespace check_DECAL_FILE_COLOR_MAP { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, color_map)==56, "Check DECAL_FILE_COLOR_MAP offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_NUM_DECALS { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, num_decals)==12, "Check SHADER_CLUSTER_INFO_NUM_DECALS offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_NUM_LIGHTS { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, num_lights)==16, "Check SHADER_CLUSTER_INFO_NUM_LIGHTS offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_LIGHT_CLUSTER_DATA_OFFSET { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, light_cluster_data_offset)==20, "Check SHADER_CLUSTER_INFO_LIGHT_CLUSTER_DATA_OFFSET offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_LIGHT_DATA_OFFSET { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, light_data_offset)==24, "Check SHADER_CLUSTER_INFO_LIGHT_DATA_OFFSET offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_CLUSTER_WIDTH { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, cluster_width)==28, "Check SHADER_CLUSTER_INFO_CLUSTER_WIDTH offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_GRID_SIZE { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, grid_size)==0, "Check SHADER_CLUSTER_INFO_GRID_SIZE offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_INV_PROJ_MAT { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, inv_proj_mat)==32, "Check SHADER_CLUSTER_INFO_INV_PROJ_MAT offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_VIEWPORT { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, viewport)==96, "Check SHADER_CLUSTER_INFO_VIEWPORT offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_Z_NEAR { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, z_near)==112, "Check SHADER_CLUSTER_INFO_Z_NEAR offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_Z_MULT { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, z_mult)==116, "Check SHADER_CLUSTER_INFO_Z_MULT offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_PAD3 { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, pad3)==120, "Check SHADER_CLUSTER_INFO_PAD3 offset"); } }
namespace { namespace check_SHADER_CLUSTER_INFO_PAD4 { using lc_type=ShaderClusterInfo; static_assert(__builtin_offsetof(lc_type, pad4)==124, "Check SHADER_CLUSTER_INFO_PAD4 offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_TINT { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_tint)==48, "Check SHADER_DECAL_DECAL_TINT offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_SCALE { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_scale)==0, "Check SHADER_DECAL_DECAL_SCALE offset"); } }
namespace { namespace check_DECAL_OBJECT_SPAWN_TIME { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, spawn_time_)==680, "Check DECAL_OBJECT_SPAWN_TIME offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_SPAWN_TIME { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_spawn_time)==12, "Check SHADER_DECAL_DECAL_SPAWN_TIME offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_ROTATION { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_rotation)==16, "Check SHADER_DECAL_DECAL_ROTATION offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_POSITION { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_position)==32, "Check SHADER_DECAL_DECAL_POSITION offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_PAD1 { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_pad1)==44, "Check SHADER_DECAL_DECAL_PAD1 offset"); } }
namespace { namespace check_DECAL_OBJECT_TEXTURE { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, texture)==688, "Check DECAL_OBJECT_TEXTURE offset"); } }
namespace { namespace check_DECAL_TEXTURE_COLOR_TEXTURE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, color_texture_ref)==32, "Check DECAL_TEXTURE_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_UV_START { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, uv_start)==16, "Check TEXTURE_ATLAS_REF_UV_START offset"); } }
namespace { namespace check_VEC2_ENTRIES { using lc_type=vec2; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC2_ENTRIES offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_UV { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_uv)==64, "Check SHADER_DECAL_DECAL_UV offset"); } }
namespace { namespace check_TEXTURE_ATLAS_REF_UV_SIZE { using lc_type=TextureAtlasRef; static_assert(__builtin_offsetof(lc_type, uv_size)==24, "Check TEXTURE_ATLAS_REF_UV_SIZE offset"); } }
namespace { namespace check_DECAL_TEXTURE_NORMAL_TEXTURE_REF { using lc_type=DecalTexture; static_assert(__builtin_offsetof(lc_type, normal_texture_ref)==72, "Check DECAL_TEXTURE_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_SHADER_DECAL_DECAL_NORMAL { using lc_type=ShaderDecal; static_assert(__builtin_offsetof(lc_type, decal_normal)==80, "Check SHADER_DECAL_DECAL_NORMAL offset"); } }
namespace { namespace check_GRID_X_MIN { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, x_min)==0, "Check GRID_X_MIN offset"); } }
namespace { namespace check_GRID_X_MAX { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, x_max)==4, "Check GRID_X_MAX offset"); } }
namespace { namespace check_GRID_Y_MIN { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, y_min)==8, "Check GRID_Y_MIN offset"); } }
namespace { namespace check_GRID_Y_MAX { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, y_max)==12, "Check GRID_Y_MAX offset"); } }
namespace { namespace check_GRID_Z_MIN { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, z_min)==16, "Check GRID_Z_MIN offset"); } }
namespace { namespace check_GRID_Z_MAX { using lc_type=DecalClusterBounds::Grid; static_assert(__builtin_offsetof(lc_type, z_max)==20, "Check GRID_Z_MAX offset"); } }
namespace { namespace check_CLUSTER_DATA_ITEM { using lc_type=SceneGraph::ClusterData; static_assert(__builtin_offsetof(lc_type, item)==4, "Check CLUSTER_DATA_ITEM offset"); } }
namespace { namespace check_CLUSTER_DATA_NEXT { using lc_type=SceneGraph::ClusterData; static_assert(__builtin_offsetof(lc_type, next)==0, "Check CLUSTER_DATA_NEXT offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS { using lc_type=DynamicLightCollection; static_assert(__builtin_offsetof(lc_type, dynamic_lights)==0, "Check DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS offset"); } }
namespace { namespace check_SHADER_LIGHT_PADDING { using lc_type=ShaderLight; static_assert(__builtin_offsetof(lc_type, padding)==28, "Check SHADER_LIGHT_PADDING offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_POS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check DYNAMIC_LIGHT_POS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_RADIUS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, radius)==28, "Check DYNAMIC_LIGHT_RADIUS offset"); } }
namespace { namespace check_SHADER_LIGHT_POS { using lc_type=ShaderLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SHADER_LIGHT_POS offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_SHADER_LIGHT_RADIUS { using lc_type=ShaderLight; static_assert(__builtin_offsetof(lc_type, radius)==12, "Check SHADER_LIGHT_RADIUS offset"); } }
namespace { namespace check_SHADER_LIGHT_COLOR { using lc_type=ShaderLight; static_assert(__builtin_offsetof(lc_type, color)==16, "Check SHADER_LIGHT_COLOR offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLOR { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, color)==16, "Check DYNAMIC_LIGHT_COLOR offset"); } }
namespace { namespace check_ENGINE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, gui)==320, "Check ENGINE_GUI offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_DECAL_TEXTURES_COLORATLAS { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, coloratlas)==16, "Check DECAL_TEXTURES_COLORATLAS offset"); } }
namespace { namespace check_TEXTURE_ATLAS_ATLAS_TEXTURE { using lc_type=TextureAtlas; static_assert(__builtin_offsetof(lc_type, atlas_texture)==84, "Check TEXTURE_ATLAS_ATLAS_TEXTURE offset"); } }
namespace { namespace check_DECAL_TEXTURES_NORMALATLAS { using lc_type=DecalTextures; static_assert(__builtin_offsetof(lc_type, normalatlas)==24, "Check DECAL_TEXTURES_NORMALATLAS offset"); } }
namespace { namespace check_GRAPHICS_SCENE_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_dims)==1440, "Check GRAPHICS_SCENE_DIMS offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SKY_SKY_ROTATION { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_rotation)==2976, "Check SKY_SKY_ROTATION offset"); } }
namespace { namespace check_SKY_SKY_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_tint)==2980, "Check SKY_SKY_TINT offset"); } }
namespace { namespace check_SKY_SKY_BASE_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_base_tint)==2992, "Check SKY_SKY_BASE_TINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_WHITE_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_white_point)==988, "Check GRAPHICS_HDR_WHITE_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLACK_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_black_point)==992, "Check GRAPHICS_HDR_BLACK_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLOOM_MULT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_bloom_mult)==996, "Check GRAPHICS_HDR_BLOOM_MULT offset"); } }
namespace { namespace check_OBJECT_NAME { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, name)==8, "Check OBJECT_NAME offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, cube_map_ref)==652, "Check REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_DIRTY { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check REFLECTION_CAPTURE_OBJECT_DIRTY offset"); } }
extern char global_shader_suffix_storage[kGlobalShaderSuffixLen];
static_assert(sizeof(global_shader_suffix_storage) == 1024, "Global layout of global_shader_suffix_storage");
static_assert(sizeof(last_ofr_is_valid) == 1, "Global layout of last_ofr_is_valid");
static_assert(sizeof(g_character_decals_enabled) == 1, "Global layout of g_character_decals_enabled");
static_assert(sizeof(kUseShadowCache) == 1, "Global layout of kUseShadowCache");
static_assert(sizeof(BulletWorld)==440, "Check bullet_world delete");
static_assert(sizeof(ParticleSystem)==16320, "Check particle_system delete");
static_assert(std::has_virtual_destructor<Level>::value, "Check level delete");
static_assert(sizeof(MapEditor)==23392, "Check map_editor delete");
static_assert(std::has_virtual_destructor<DecalObject>::value, "Check decal_object delete");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Collision>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<DetailObjectSurfaceDrawCall>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<EnvObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MovementObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<SceneGraph::ClusterData>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::set<std::pair<int, int>>) == 48, "container ABI");
static_assert(sizeof(std::vector<Collision>) == 24, "container ABI");
static_assert(sizeof(std::vector<DetailObjectSurfaceDrawCall>) == 24, "container ABI");
static_assert(sizeof(std::vector<EnvObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<LightVolumeObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<MovementObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");
static_assert(sizeof(std::vector<RiggedObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<SceneGraph::ClusterData>) == 24, "container ABI");
static_assert(sizeof(std::vector<SceneGraph::PosingCharacter>) == 24, "container ABI");
static_assert(sizeof(std::vector<ShadowCacheObjectLightBounds>) == 24, "container ABI");
static_assert(sizeof(std::vector<TerrainObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<TextureRef>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");
static_assert(sizeof(std::vector<unsigned short>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Collision)==48, "Rust element width");
static_assert(sizeof(DetailObjectSurfaceDrawCall)==24, "Rust element width");
static_assert(sizeof(EnvObject *) == 8, "Element size for EnvObject *");
static_assert(sizeof(LightVolumeObject *) == 8, "Element size for LightVolumeObject *");
static_assert(sizeof(MovementObject *) == 8, "Element size for MovementObject *");
static_assert(sizeof(Object *) == 8, "Element size for Object *");
static_assert(sizeof(SceneGraph::ClusterData)==8, "Rust element width");
static_assert(sizeof(ShadowCacheObjectLightBounds)==20, "Rust element width");
static_assert(sizeof(TerrainObject *) == 8, "Element size for TerrainObject *");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(unsigned short) == 2, "Element size for unsigned short");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_set<int>>::Node)==16 && sizeof(lc::HashLayout<std::unordered_set<int>>::Value)==4, "Rust Hash node");
static_assert(sizeof(std::unique_ptr<PlantComponent>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, decal_object_dispose, DecalObject, &DecalObject::Dispose, LichField::none);
LICH_SLOT(world, hotspot_draw, Hotspot, &Hotspot::Draw, LichField::none);

static_assert(sizeof(ObjectSanityState) == 12 && std::is_trivially_copyable<ObjectSanityState>::value, "Rust value assignment");
static_assert(sizeof(ShaderClusterInfo) == 128 && std::is_trivially_copyable<ShaderClusterInfo>::value, "Rust value assignment");

static_assert(sizeof(SceneLight) == 28, "Rust construction layout");
static_assert(sizeof(std::array<Limit, 4>) == 64, "Rust construction layout");
static_assert(sizeof(SceneGraph::ClusterData) == 8, "Rust construction layout");

#include "value_method.h"
LICH_VALUE(sanity, Object, GetSanity, ObjectSanityState);
LICH_VALUE(at_point, Object, GetColorAtPoint, vec3, const vec3&, int*);
LICH_VALUE(material, Object, GetMaterial, MaterialRef, const vec3&, int*);
static_assert(lich_direct_value<vec3, 3>() && lich_direct_value<ObjectSanityState, 3>(), "Object values");
static_assert(!std::is_trivially_destructible<MaterialRef>::value, "indirect material result");

static_assert(sizeof(ObjectSanityState)==12, "Rust fixed array layout");

static_assert(sizeof(UniformRingBuffer)==24 && sizeof(ShaderClusterInfo)==128,"static storage layout");
