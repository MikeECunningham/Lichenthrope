// ABI storage, native library calls and class dispatch for Graphics/raytrace.
// Game logic lives in ../src/graphics/raytrace.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: raytrace.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See raytrace.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "raytrace.h"

#include <Graphics/camera.h>
#include <Graphics/detailobjectsurface.h>
#include <Graphics/graphics.h>
#include <Graphics/models.h>
#include <Graphics/textures.h>
#include <Graphics/render_backend.h>
#include <Graphics/sky.h>
#include <Graphics/temporal.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_nrd.h>
#include <Graphics/Vulkan/vk_rt.h>
#include <Editors/entity_type.h>
#include <Internal/config.h>
#include <Internal/profiler.h>
#include <Internal/timer.h>
#include <Logging/logdata.h>
#include <Main/scenegraph.h>
#include <Math/quaternions.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/decalobject.h>
#include <Objects/envobject.h>
#undef near  // (windows.h's, through decalobject.h: a name below)
#undef far
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Objects/riggedobject.h>
#include <Objects/terrainobject.h>

#include <algorithm>
#include <cfloat>
#include <unordered_map>
#include <cmath>
#include <cstring>
#include <string>

extern Config config;
extern Timer game_timer;

namespace Raytrace {
namespace {

struct State {
    // At the lighting resolution (VkRt::LightingPass): the raw result and the denoiser's history,
    // this frame's [current] and last frame's; the mask the colour pass reads; what sizes
    // the penumbras
    TextureRef raw[2], history[2], mask, extra;
    // GI's (rt_gi): its raw result and directions (NRD's input), what the colour pass reads
    // (REBLUR's SH0 and SH1)
    TextureRef gi_raw, gi_dir, gi_sh0[2], gi_sh1[2];
    bool gi_ready = false;
    bool builtin_gi_last = false;
    std::string gi_level;  // (the level the radiance cache holds: another empties it)
    std::vector<float> lights;  // (the scene's point lights in view, LightingPass::lights)
    std::vector<float> grass;   // (a grass surface's instances' transforms, this frame's)
    size_t grass_count = 0;
    // What glows (lava, #GLOW, #EMISSIVE), this scene's: its box (its model's, in its own
    // space) and where it is, for the lights by it (GatherLights: a lamp's, not a fill's)
    struct Emitter {
        mat4 transform, inverse;
        vec3 min, max;
    };
    std::vector<Emitter> emitters;
    int current = 0;
    int width = 0, height = 0;
    int auto_scene_width = 0, auto_scene_height = 0;
    bool auto_gi = false;
    int auto_percent = 100;
    bool ready = false;
    uint32_t frame = 0;
    // Last frame's trace, if there was one: where its history goes on from
    bool have_prev = false;
    uint64_t prev_presented = 0;
    mat4 prev_proj_view;
    vec3 prev_camera;
    // NRD's: last frame's unjittered world-to-clip, view and (NRD's, rows flipped)
    // projection; whether NRD denoised it
    mat4 prev_unjittered, prev_view, prev_nrd_proj;
    bool nrd_last = false;
    // The level's light probes as a regular grid for GI's hits (VkRt::LightingPass::
    // probe_grid): the colour pass's ambient light at any point, as LightProbeCollection
    // interpolates it, sampled at the grid's corners. Built a slice of points a frame once
    // the probes are done baking, again when they change
    struct ProbeGrid {
        std::vector<uint32_t> data;      // (the finished one's points, 12 words each)
        uint64_t version = 0;
        int data_dims[3] = {0, 0, 0};
        float data_min[3] = {}, data_inv[3] = {};
        std::vector<uint32_t> building;  // (the next one, part done)
        uint64_t source = 0;             // (what the probes were when it was started)
        int dims[3] = {0, 0, 0};
        vec3 min, cell;
        int next = 0, guess = -1;
        bool active = false;
    } probes;
    // What GI's hits read of the game's ambient light (VkRt::LightingPass::probe_grid): a
    // header of 16 words (the grid's points a side and 1 if there is one; its first point;
    // 1 / its step; the shadow decals' count and first word), the grid's points, then the
    // level's shadow decals (16 words: world to the decal's box (3 rows of 4), its kind,
    // its tint's first channel). A new version when either changes
    std::vector<uint32_t> ambient;
    uint64_t ambient_version = 0;
    uint64_t ambient_grid = ~0ull, ambient_decals = 0;
};
static_assert(sizeof(State)==688,"Raytrace history size");

// An object's colour texture (an alpha-tested one's alpha cuts it out; reflections see it), 0: none

// How far an object's texture moves down a second (envobject.vert #SCROLL_*: water)

// A plant as its draw places and moves it (EnvObject's batch: the bend a push gives it in
// its rotation, its shake in the colour tint's alpha; envobject.vert #PLANT the wind)

// What the colour pass draws: static meshes that aren't transparent or invisible, the
// terrain, items, characters (skinned as their draw does)
// A model's box in its own space (its vertices'), worked out once

// What an object file's shader name says about its surface, read once per object file
// (the gather walks every static mesh each frame: no string searches there)
struct ShaderTraits {
    std::string shader;  // (the name it was read from: one that changed is read again)
    bool invisible = false, alpha = false, metalness_pbr = false, plant = false, waterfall = false;
    float scroll = 0.0f, emission = 0.0f;
};

// The point lights as the colour pass has them (SceneGraph's ShaderLight: its light reaches
// half the radius), those whose reach is in view; the nearest kMaxLights if there are more

// An IEEE half's bits (round to nearest; the probes' colours: no NaNs, nothing tiny matters)

// The level's light probes, as GI's grid (State::ProbeGrid): what they are now (none:
// 0), started over when that changes and the probes aren't baking; a slice of points a
// frame; the finished grid's version bumped

// What GI's hits read of the game's ambient light (State::ambient): the probes' grid and
// the level's shadow decals (the colour pass's ambient_mult and env_ambient_mult: what
// keeps a cave dark), made again when either changes

// Choose once on entering Auto, resizing the scene or changing the GI workload.
// Rechecking free VRAM every frame would count our live images against the next frame.

}  // namespace

}  // namespace Raytrace

namespace {
    struct Near {
        float distance;
        size_t index;
    };
}

namespace { namespace check_ENV_OBJECT_TEXTURE_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, texture_ref_)==808, "Check ENV_OBJECT_TEXTURE_REF offset"); } }
namespace { namespace check_ENV_OBJECT_PLANT_COMPONENT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, plant_component_)==656, "Check ENV_OBJECT_PLANT_COMPONENT offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_RADIUS { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_radius_)==688, "Check ENV_OBJECT_SPHERE_RADIUS offset"); } }
namespace { namespace check_ENV_OBJECT_ATTACHED { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, attached_)==1080, "Check ENV_OBJECT_ATTACHED offset"); } }
namespace { namespace check_PLANT_POSE_TRANSFORM { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check PLANT_POSE_TRANSFORM offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_PLANT_POSE_SCALE { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, scale)==64, "Check PLANT_POSE_SCALE offset"); } }
namespace { namespace check_PLANT_POSE_TRANSLATION { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, translation)==92, "Check PLANT_POSE_TRANSLATION offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_PLANT_POSE_ROTATION { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, rotation)==76, "Check PLANT_POSE_ROTATION offset"); } }
namespace { namespace check_PLANT_POSE_TIME { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, time)==104, "Check PLANT_POSE_TIME offset"); } }
namespace { namespace check_PLANT_POSE_SHAKE { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, shake)==108, "Check PLANT_POSE_SHAKE offset"); } }
namespace { namespace check_SURFACE_SCROLL { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, scroll)==8, "Check SURFACE_SCROLL offset"); } }
namespace { namespace check_PLANT_POSE_SCROLL { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, scroll)==112, "Check PLANT_POSE_SCROLL offset"); } }
namespace { namespace check_SURFACE_WATERFALL { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, waterfall)==20, "Check SURFACE_WATERFALL offset"); } }
namespace { namespace check_PLANT_POSE_WATERFALL { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, waterfall)==116, "Check PLANT_POSE_WATERFALL offset"); } }
namespace { namespace check_ENV_OBJECT_SPHERE_CENTER { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, sphere_center_)==692, "Check ENV_OBJECT_SPHERE_CENTER offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::__detail::_Node_iterator<std::pair<const int, std::pair<vec3, vec3>>, false, false>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, std::pair<vec3, vec3>>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<vec3, vec3>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<vec3, vec3>; static_assert(__builtin_offsetof(lc_type, second)==12, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SHADER_TRAITS_SHADER { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, shader)==0, "Check SHADER_TRAITS_SHADER offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_SHADER_TRAITS_INVISIBLE { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, invisible)==32, "Check SHADER_TRAITS_INVISIBLE offset"); } }
namespace { namespace check_SHADER_TRAITS_ALPHA { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, alpha)==33, "Check SHADER_TRAITS_ALPHA offset"); } }
namespace { namespace check_SHADER_TRAITS_METALNESS_PBR { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, metalness_pbr)==34, "Check SHADER_TRAITS_METALNESS_PBR offset"); } }
namespace { namespace check_SHADER_TRAITS_PLANT { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, plant)==35, "Check SHADER_TRAITS_PLANT offset"); } }
namespace { namespace check_SHADER_TRAITS_WATERFALL { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, waterfall)==36, "Check SHADER_TRAITS_WATERFALL offset"); } }
namespace { namespace check_SHADER_TRAITS_SCROLL { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, scroll)==40, "Check SHADER_TRAITS_SCROLL offset"); } }
namespace { namespace check_SHADER_TRAITS_EMISSION { using lc_type=Raytrace::ShaderTraits; static_assert(__builtin_offsetof(lc_type, emission)==44, "Check SHADER_TRAITS_EMISSION offset"); } }
namespace { namespace check_STATE_EMITTERS { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, emitters)==144, "Check STATE_EMITTERS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_)==13192, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_OBJECT_TRANSPARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transparent)==226, "Check OBJECT_TRANSPARENT offset"); } }
namespace { namespace check_ENV_OBJECT_OFR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr)==664, "Check ENV_OBJECT_OFR offset"); } }
namespace { namespace check_SURFACE_TEXTURE { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, texture)==0, "Check SURFACE_TEXTURE offset"); } }
namespace { namespace check_SURFACE_ALPHA_TESTED { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, alpha_tested)==4, "Check SURFACE_ALPHA_TESTED offset"); } }
namespace { namespace check_OBJECT_FILE_DOUBLE_SIDED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, double_sided)==737, "Check OBJECT_FILE_DOUBLE_SIDED offset"); } }
namespace { namespace check_SURFACE_DOUBLE_SIDED { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, double_sided)==12, "Check SURFACE_DOUBLE_SIDED offset"); } }
namespace { namespace check_SURFACE_TINT { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, tint)==24, "Check SURFACE_TINT offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_TEXTURE_REF { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_texture_ref_)==832, "Check ENV_OBJECT_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_SURFACE_TINT_MASK { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, tint_mask)==36, "Check SURFACE_TINT_MASK offset"); } }
namespace { namespace check_SURFACE_EMISSION { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, emission)==16, "Check SURFACE_EMISSION offset"); } }
namespace { namespace check_SURFACE_EMITTER { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, emitter)==13, "Check SURFACE_EMITTER offset"); } }
namespace { namespace check_ENV_OBJECT_MODEL_ID { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, model_id_)==1072, "Check ENV_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_EMITTER_TRANSFORM { using lc_type=Raytrace::State::Emitter; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check EMITTER_TRANSFORM offset"); } }
namespace { namespace check_EMITTER_INVERSE { using lc_type=Raytrace::State::Emitter; static_assert(__builtin_offsetof(lc_type, inverse)==64, "Check EMITTER_INVERSE offset"); } }
namespace { namespace check_EMITTER_MIN { using lc_type=Raytrace::State::Emitter; static_assert(__builtin_offsetof(lc_type, min)==128, "Check EMITTER_MIN offset"); } }
namespace { namespace check_EMITTER_MAX { using lc_type=Raytrace::State::Emitter; static_assert(__builtin_offsetof(lc_type, max)==140, "Check EMITTER_MAX offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_TERRAIN_OBJECT_TERRAIN { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, terrain_)==664, "Check TERRAIN_OBJECT_TERRAIN offset"); } }
namespace { namespace check_TERRAIN_COLOR_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, color_texture_ref)==224, "Check TERRAIN_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_STATE_GRASS { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, grass)==112, "Check STATE_GRASS offset"); } }
namespace { namespace check_DETAIL_INSTANCE_EMBED { using lc_type=DetailInstance; static_assert(__builtin_offsetof(lc_type, embed)==8, "Check DETAIL_INSTANCE_EMBED offset"); } }
namespace { namespace check_DETAIL_INSTANCE_HEIGHT_SCALE { using lc_type=DetailInstance; static_assert(__builtin_offsetof(lc_type, height_scale)==12, "Check DETAIL_INSTANCE_HEIGHT_SCALE offset"); } }
namespace { namespace check_SURFACE_GRASS { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, grass)==21, "Check SURFACE_GRASS offset"); } }
namespace { namespace check_TERRAIN_DETAIL_OBJECT_SURFACES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_object_surfaces)==136, "Check TERRAIN_DETAIL_OBJECT_SURFACES offset"); } }
namespace { namespace check_STATE_GRASS_COUNT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, grass_count)==136, "Check STATE_GRASS_COUNT offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_PROXY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==2328, "Check RIGGED_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_display_bone_matrices)==2304, "Check RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_matrices)==2392, "Check RIGGED_OBJECT_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_LOD_LEVEL { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, lod_level)==6560, "Check RIGGED_OBJECT_LOD_LEVEL offset"); } }
namespace { namespace check_RIGGED_OBJECT_MODEL_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, model_id)==1044, "Check RIGGED_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_TEXTURE_REF { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, texture_ref)==976, "Check RIGGED_OBJECT_TEXTURE_REF offset"); } }
namespace { namespace check_STATE_LIGHTS { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, lights)==88, "Check STATE_LIGHTS offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_light_collection)==584, "Check SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_RADIUS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, radius)==28, "Check DYNAMIC_LIGHT_RADIUS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_COLOR { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, color)==16, "Check DYNAMIC_LIGHT_COLOR offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_POS { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check DYNAMIC_LIGHT_POS offset"); } }
namespace { namespace check_DYNAMIC_LIGHT_ID { using lc_type=DynamicLight; static_assert(__builtin_offsetof(lc_type, id)==0, "Check DYNAMIC_LIGHT_ID offset"); } }
namespace { namespace check_STATE_PROBES { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, probes)==488, "Check STATE_PROBES offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TET_MESH { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, tet_mesh)==32, "Check LIGHT_PROBE_COLLECTION_TET_MESH offset"); } }
namespace { namespace check_TET_MESH_TET_POINTS { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, tet_points)==24, "Check TET_MESH_TET_POINTS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_POS { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check LIGHT_PROBE_POS offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_LIGHT_PROBE_NEGATIVE { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, negative)==16, "Check LIGHT_PROBE_NEGATIVE offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TO_PROCESS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, to_process)==144, "Check LIGHT_PROBE_COLLECTION_TO_PROCESS offset"); } }
namespace { namespace check_PROBE_GRID_SOURCE { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, source)==96, "Check PROBE_GRID_SOURCE offset"); } }
namespace { namespace check_PROBE_GRID_ACTIVE { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, active)==148, "Check PROBE_GRID_ACTIVE offset"); } }
namespace { namespace check_PROBE_GRID_BUILDING { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, building)==72, "Check PROBE_GRID_BUILDING offset"); } }
namespace { namespace check_PROBE_GRID_DATA { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, data)==0, "Check PROBE_GRID_DATA offset"); } }
namespace { namespace check_PROBE_GRID_VERSION { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, version)==24, "Check PROBE_GRID_VERSION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_PROBE_GRID_DIMS { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, dims)==104, "Check PROBE_GRID_DIMS offset"); } }
namespace { namespace check_PROBE_GRID_MIN { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, min)==116, "Check PROBE_GRID_MIN offset"); } }
namespace { namespace check_PROBE_GRID_CELL { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, cell)==128, "Check PROBE_GRID_CELL offset"); } }
namespace { namespace check_PROBE_GRID_NEXT { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, next)==140, "Check PROBE_GRID_NEXT offset"); } }
namespace { namespace check_PROBE_GRID_GUESS { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, guess)==144, "Check PROBE_GRID_GUESS offset"); } }
namespace { namespace check_PROBE_GRID_DATA_DIMS { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, data_dims)==32, "Check PROBE_GRID_DATA_DIMS offset"); } }
namespace { namespace check_PROBE_GRID_DATA_MIN { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, data_min)==44, "Check PROBE_GRID_DATA_MIN offset"); } }
namespace { namespace check_PROBE_GRID_DATA_INV { using lc_type=Raytrace::State::ProbeGrid; static_assert(__builtin_offsetof(lc_type, data_inv)==56, "Check PROBE_GRID_DATA_INV offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_objects_)==13312, "Check SCENE_GRAPH_DECAL_OBJECTS offset"); } }
namespace { namespace check_DECAL_OBJECT_DECAL_FILE_REF { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, decal_file_ref)==704, "Check DECAL_OBJECT_DECAL_FILE_REF offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }
namespace { namespace check_STATE_AMBIENT_GRID { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, ambient_grid)==672, "Check STATE_AMBIENT_GRID offset"); } }
namespace { namespace check_STATE_AMBIENT_DECALS { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, ambient_decals)==680, "Check STATE_AMBIENT_DECALS offset"); } }
namespace { namespace check_STATE_AMBIENT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, ambient)==640, "Check STATE_AMBIENT offset"); } }
namespace { namespace check_STATE_AMBIENT_VERSION { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, ambient_version)==664, "Check STATE_AMBIENT_VERSION offset"); } }
namespace { namespace check_STATE_AUTO_SCENE_WIDTH { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, auto_scene_width)==180, "Check STATE_AUTO_SCENE_WIDTH offset"); } }
namespace { namespace check_STATE_AUTO_SCENE_HEIGHT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, auto_scene_height)==184, "Check STATE_AUTO_SCENE_HEIGHT offset"); } }
namespace { namespace check_STATE_AUTO_GI { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, auto_gi)==188, "Check STATE_AUTO_GI offset"); } }
namespace { namespace check_STATE_MASK { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, mask)==16, "Check STATE_MASK offset"); } }
namespace { namespace check_STATE_AUTO_PERCENT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, auto_percent)==192, "Check STATE_AUTO_PERCENT offset"); } }
namespace { namespace check_STATE_WIDTH { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, width)==172, "Check STATE_WIDTH offset"); } }
namespace { namespace check_STATE_HEIGHT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, height)==176, "Check STATE_HEIGHT offset"); } }
namespace { namespace check_STATE_GI_RAW { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_raw)==24, "Check STATE_GI_RAW offset"); } }
namespace { namespace check_STATE_GI_DIR { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_dir)==28, "Check STATE_GI_DIR offset"); } }
namespace { namespace check_STATE_GI_SH0 { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_sh0)==32, "Check STATE_GI_SH0 offset"); } }
namespace { namespace check_STATE_GI_SH1 { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_sh1)==40, "Check STATE_GI_SH1 offset"); } }
namespace { namespace check_STATE_NRD_LAST { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, nrd_last)==484, "Check STATE_NRD_LAST offset"); } }
namespace { namespace check_STATE_RAW { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, raw)==0, "Check STATE_RAW offset"); } }
namespace { namespace check_STATE_HISTORY { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, history)==8, "Check STATE_HISTORY offset"); } }
namespace { namespace check_STATE_EXTRA { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, extra)==20, "Check STATE_EXTRA offset"); } }
namespace { namespace check_STATE_BUILTIN_GI_LAST { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, builtin_gi_last)==49, "Check STATE_BUILTIN_GI_LAST offset"); } }
namespace { namespace check_STATE_HAVE_PREV { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, have_prev)==204, "Check STATE_HAVE_PREV offset"); } }
namespace { namespace check_STATE_GI_LEVEL { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_level)==56, "Check STATE_GI_LEVEL offset"); } }
namespace { namespace check_STATE_READY { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, ready)==196, "Check STATE_READY offset"); } }
namespace { namespace check_STATE_GI_READY { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, gi_ready)==48, "Check STATE_GI_READY offset"); } }
namespace { namespace check_STATE_PREV_PRESENTED { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_presented)==208, "Check STATE_PREV_PRESENTED offset"); } }
namespace { namespace check_STATE_PREV_CAMERA { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_camera)==280, "Check STATE_PREV_CAMERA offset"); } }
namespace { namespace check_STATE_CURRENT { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, current)==168, "Check STATE_CURRENT offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_framebuffer_exists)==1160, "Check GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_depth_tex)==1284, "Check GRAPHICS_MULTISAMPLE_DEPTH_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_LIGHTING_PASS_DEPTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check LIGHTING_PASS_DEPTH offset"); } }
namespace { namespace check_LIGHTING_PASS_RAW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, raw)==4, "Check LIGHTING_PASS_RAW offset"); } }
namespace { namespace check_LIGHTING_PASS_RAW_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, raw_prev)==8, "Check LIGHTING_PASS_RAW_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, history)==16, "Check LIGHTING_PASS_HISTORY offset"); } }
namespace { namespace check_LIGHTING_PASS_HISTORY_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, history_prev)==12, "Check LIGHTING_PASS_HISTORY_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_MASK { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, mask)==20, "Check LIGHTING_PASS_MASK offset"); } }
namespace { namespace check_LIGHTING_PASS_EXTRA { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, extra)==24, "Check LIGHTING_PASS_EXTRA offset"); } }
namespace { namespace check_LIGHTING_PASS_WIDTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, width)==28, "Check LIGHTING_PASS_WIDTH offset"); } }
namespace { namespace check_LIGHTING_PASS_HEIGHT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, height)==32, "Check LIGHTING_PASS_HEIGHT offset"); } }
namespace { namespace check_LIGHTING_PASS_INV_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, inv_view_proj)==36, "Check LIGHTING_PASS_INV_VIEW_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_HAS_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, has_history)==164, "Check LIGHTING_PASS_HAS_HISTORY offset"); } }
namespace { namespace check_STATE_PREV_PROJ_VIEW { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_proj_view)==216, "Check STATE_PREV_PROJ_VIEW offset"); } }
namespace { namespace check_LIGHTING_PASS_REPROJECTION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, reprojection)==100, "Check LIGHTING_PASS_REPROJECTION offset"); } }
namespace { namespace check_LIGHTING_PASS_DENOISE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, denoise)==165, "Check LIGHTING_PASS_DENOISE offset"); } }
namespace { namespace check_LIGHTING_PASS_CAMERA { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, camera)==168, "Check LIGHTING_PASS_CAMERA offset"); } }
namespace { namespace check_LIGHTING_PASS_NEAR_PLANE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, near_plane)==180, "Check LIGHTING_PASS_NEAR_PLANE offset"); } }
namespace { namespace check_LIGHTING_PASS_PIXEL_ANGLE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, pixel_angle)==184, "Check LIGHTING_PASS_PIXEL_ANGLE offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun)==188, "Check LIGHTING_PASS_SUN offset"); } }
namespace { namespace check_LIGHTING_PASS_CONE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, cone)==200, "Check LIGHTING_PASS_CONE offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun_rays)==204, "Check LIGHTING_PASS_SUN_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_AO_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ao_rays)==208, "Check LIGHTING_PASS_AO_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_AO_RANGE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ao_range)==212, "Check LIGHTING_PASS_AO_RANGE offset"); } }
namespace { namespace check_STATE_FRAME { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, frame)==200, "Check STATE_FRAME offset"); } }
namespace { namespace check_LIGHTING_PASS_FRAME { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, frame)==216, "Check LIGHTING_PASS_FRAME offset"); } }
namespace { namespace check_LIGHTING_PASS_BIAS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, bias)==220, "Check LIGHTING_PASS_BIAS offset"); } }
namespace { namespace check_LIGHTING_PASS_TIME { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, time)==224, "Check LIGHTING_PASS_TIME offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd)==256, "Check LIGHTING_PASS_NRD offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_RESET { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_reset)==257, "Check LIGHTING_PASS_NRD_RESET offset"); } }
namespace { namespace check_LIGHTING_PASS_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, view_proj)==380, "Check LIGHTING_PASS_VIEW_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_PREV_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, prev_view_proj)==444, "Check LIGHTING_PASS_PREV_VIEW_PROJ offset"); } }
namespace { namespace check_STATE_PREV_UNJITTERED { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_unjittered)==292, "Check STATE_PREV_UNJITTERED offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_VIEW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_view)==508, "Check LIGHTING_PASS_NRD_VIEW offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_proj)==572, "Check LIGHTING_PASS_NRD_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_VIEW_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_view_prev)==636, "Check LIGHTING_PASS_NRD_VIEW_PREV offset"); } }
namespace { namespace check_STATE_PREV_VIEW { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_view)==356, "Check STATE_PREV_VIEW offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_PROJ_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_proj_prev)==700, "Check LIGHTING_PASS_NRD_PROJ_PREV offset"); } }
namespace { namespace check_STATE_PREV_NRD_PROJ { using lc_type=Raytrace::State; static_assert(__builtin_offsetof(lc_type, prev_nrd_proj)==420, "Check STATE_PREV_NRD_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_rr)==280, "Check LIGHTING_PASS_GI_RR offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_LIGHTING_PASS_GI { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi)==258, "Check LIGHTING_PASS_GI offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RAW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_raw)==260, "Check LIGHTING_PASS_GI_RAW offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_DIR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_dir)==264, "Check LIGHTING_PASS_GI_DIR offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH0 { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh0)==268, "Check LIGHTING_PASS_GI_SH0 offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH1 { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh1)==272, "Check LIGHTING_PASS_GI_SH1 offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH0_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh0_prev)==284, "Check LIGHTING_PASS_GI_SH0_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH1_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh1_prev)==288, "Check LIGHTING_PASS_GI_SH1_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_DEBUG { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_debug)==296, "Check LIGHTING_PASS_GI_DEBUG offset"); } }
namespace { namespace check_LIGHTING_PASS_SKY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sky)==276, "Check LIGHTING_PASS_SKY offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN_COLOR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun_color)==300, "Check LIGHTING_PASS_SUN_COLOR offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_CACHE_RESET { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_cache_reset)==312, "Check LIGHTING_PASS_GI_CACHE_RESET offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_history)==292, "Check LIGHTING_PASS_GI_HISTORY offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_VOXEL { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_voxel)==316, "Check LIGHTING_PASS_GI_VOXEL offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_EMISSION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_emission)==320, "Check LIGHTING_PASS_GI_EMISSION offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SKY_LOD { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sky_lod)==324, "Check LIGHTING_PASS_GI_SKY_LOD offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SKY_SCALE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sky_scale)==328, "Check LIGHTING_PASS_GI_SKY_SCALE offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_LIGHTS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_lights)==376, "Check LIGHTING_PASS_GI_LIGHTS offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_STRENGTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_strength)==332, "Check LIGHTING_PASS_GI_STRENGTH offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_BOUNCE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_bounce)==336, "Check LIGHTING_PASS_GI_BOUNCE offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RASTER_AMBIENT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_raster_ambient)==340, "Check LIGHTING_PASS_GI_RASTER_AMBIENT offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid)==344, "Check LIGHTING_PASS_PROBE_GRID offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID_WORDS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid_words)==352, "Check LIGHTING_PASS_PROBE_GRID_WORDS offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID_VERSION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid_version)==360, "Check LIGHTING_PASS_PROBE_GRID_VERSION offset"); } }
namespace { namespace check_LIGHTING_PASS_AMBIENT_CONTRIB { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ambient_contrib)==368, "Check LIGHTING_PASS_AMBIENT_CONTRIB offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHTS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, lights)==232, "Check LIGHTING_PASS_LIGHTS offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_COUNT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_count)==240, "Check LIGHTING_PASS_LIGHT_COUNT offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_rays)==244, "Check LIGHTING_PASS_LIGHT_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_SIZE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_size)==248, "Check LIGHTING_PASS_LIGHT_SIZE offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_CLEARANCE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_clearance)==252, "Check LIGHTING_PASS_LIGHT_CLEARANCE offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_CULL { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_cull)==372, "Check LIGHTING_PASS_LIGHT_CULL offset"); } }
static_assert(
    sizeof(VkRt::PlantPose)==120 &&
    __builtin_offsetof(VkRt::PlantPose,scale)==64 &&
    sizeof(decltype(VkRt::PlantPose::scale))==12 &&
    __builtin_offsetof(VkRt::PlantPose,rotation)==76 &&
    sizeof(decltype(VkRt::PlantPose::rotation))==16, "Check plant_pose defaults");
static_assert(sizeof(VkRt::Surface)==40 && __builtin_offsetof(VkRt::Surface,tint)==24 && sizeof(decltype(VkRt::Surface::tint))==12, "Check surface defaults");
static_assert(sizeof(Raytrace::State::Emitter)==152, "Check Raytrace::State::Emitter destruction");
static_assert(
    sizeof(VkRt::LightingPass)==768 &&
    __builtin_offsetof(VkRt::LightingPass,denoise)==165 &&
    sizeof(decltype(VkRt::LightingPass::denoise))==1 &&
    __builtin_offsetof(VkRt::LightingPass,near_plane)==180 &&
    sizeof(decltype(VkRt::LightingPass::near_plane))==4 &&
    __builtin_offsetof(VkRt::LightingPass,pixel_angle)==184 &&
    sizeof(decltype(VkRt::LightingPass::pixel_angle))==4 &&
    __builtin_offsetof(VkRt::LightingPass,sun_rays)==204 &&
    sizeof(decltype(VkRt::LightingPass::sun_rays))==4 &&
    __builtin_offsetof(VkRt::LightingPass,ao_range)==212 &&
    sizeof(decltype(VkRt::LightingPass::ao_range))==4 &&
    __builtin_offsetof(VkRt::LightingPass,light_size)==248 &&
    sizeof(decltype(VkRt::LightingPass::light_size))==4 &&
    __builtin_offsetof(VkRt::LightingPass,light_clearance)==252 &&
    sizeof(decltype(VkRt::LightingPass::light_clearance))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_voxel)==316 &&
    sizeof(decltype(VkRt::LightingPass::gi_voxel))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_emission)==320 &&
    sizeof(decltype(VkRt::LightingPass::gi_emission))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_sky_lod)==324 &&
    sizeof(decltype(VkRt::LightingPass::gi_sky_lod))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_sky_scale)==328 &&
    sizeof(decltype(VkRt::LightingPass::gi_sky_scale))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_strength)==332 &&
    sizeof(decltype(VkRt::LightingPass::gi_strength))==4 &&
    __builtin_offsetof(VkRt::LightingPass,gi_bounce)==336 &&
    sizeof(decltype(VkRt::LightingPass::gi_bounce))==4 &&
    __builtin_offsetof(VkRt::LightingPass,ambient_contrib)==368 &&
    sizeof(decltype(VkRt::LightingPass::ambient_contrib))==4 &&
    __builtin_offsetof(VkRt::LightingPass,light_cull)==372 &&
    sizeof(decltype(VkRt::LightingPass::light_cull))==1 &&
    __builtin_offsetof(VkRt::LightingPass,gi_lights)==376 &&
    sizeof(decltype(VkRt::LightingPass::gi_lights))==4, "Check lighting_pass defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Near>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::unordered_map<const ObjectFile *, Raytrace::ShaderTraits>) == 56, "container ABI");
static_assert(sizeof(std::unordered_map<int, std::pair<vec3, vec3>>) == 56, "container ABI");
static_assert(sizeof(std::vector<Near>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Near)==16, "Rust element width");
static_assert(sizeof(Raytrace::State::Emitter)==152, "Rust element width");
static_assert(sizeof(float) == 4, "Element size for float");
static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");

#include "hash_node.h"
static_assert(sizeof(Raytrace::ShaderTraits)==48 && sizeof(lc::HashLayout<std::unordered_map<const ObjectFile *, Raytrace::ShaderTraits>>::Node)==64 && __builtin_offsetof(lc::HashLayout<std::unordered_map<const ObjectFile *, Raytrace::ShaderTraits>>::Value, second)==8, "Renderer cache node");
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, std::pair<vec3, vec3>>>::Node)==40 && sizeof(lc::HashLayout<std::unordered_map<int, std::pair<vec3, vec3>>>::Value)==28 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, std::pair<vec3, vec3>>>::Value,second)==4, "Rust Hash node");
static_assert(sizeof(std::unique_ptr<PlantComponent>)==1*sizeof(void*),"deleter layout");

static_assert(__builtin_offsetof(DetailObjectSurface, draw_detail_instance_transforms) == 24, "Check DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS view");
static_assert(__builtin_offsetof(DetailObjectSurface, bm.height) == 52 && sizeof(((DetailObjectSurface*)nullptr)->bm.height) == 4, "Check DETAIL_OBJECT_SURFACE_BATCH_HEIGHT view");
static_assert(__builtin_offsetof(DetailObjectSurface, detail_model_id) == 128 && sizeof(((DetailObjectSurface*)nullptr)->detail_model_id) == 4, "Check DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID view");
static_assert(__builtin_offsetof(DetailObjectSurface, view_dist) == 1400 && sizeof(((DetailObjectSurface*)nullptr)->view_dist) == 4, "Check DETAIL_OBJECT_SURFACE_VIEW_DIST view");
static_assert(__builtin_offsetof(DynamicLightObject, light_id_) == 648 && sizeof(((DynamicLightObject*)nullptr)->light_id_) == 4, "Check DYNAMIC_LIGHT_OBJECT_LIGHT_ID view");
static_assert(__builtin_offsetof(EnvObject, detail_object_surfaces) == 1120, "Check ENV_OBJECT_DETAIL_OBJECT_SURFACES view");

static_assert(sizeof(VkRt::DrawScene) == 24, "Rust construction layout");
