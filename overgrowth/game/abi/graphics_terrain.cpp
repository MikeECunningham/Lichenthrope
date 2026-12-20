// ABI storage, native library calls and class dispatch for Graphics/terrain.
// Game logic lives in ../src/graphics/terrain.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: terrain.cpp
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
#include "terrain.h"

#include <Graphics/textures.h>
#include <Graphics/camera.h>
#include <Graphics/graphics.h>
#include <Graphics/geometry.h>
#include <Graphics/bytecolor.h>
#include <Graphics/shaders.h>
#include <Graphics/sky.h>
#include <Graphics/models.h>
#include <Graphics/ColorWheel.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/common.h>
#include <Internal/checksum.h>
#include <Internal/collisiondetection.h>
#include <Internal/filesystem.h>

#include <Images/texture_data.h>
#include <Images/image_export.hpp>

#include <Math/vec3math.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Physics/physics.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Memory/stack_allocator.h>
#include <Asset/Asset/averagecolorasset.h>
#include <GUI/widgetframework.h>
#include <Memory/allocation.h>

#include <cfloat>
#include <set>
#include <algorithm>
#include <cmath>

extern SceneLight *primary_light;

static const uint16_t _terrain_cache_file_version_number = 27;

static const float kUniformScale = 2.0f;

// Dispose of terrain

// Overgrowth Online: a file shipped with the game for a terrain (its normal
// map...), found in the data paths (the game's Data is not under our working
// dir); the relative path when there is none

// Draw terrain
bool TriangleSquareIntersection2D(vec3 &min, vec3 &max, vec3 *tri_point[3]);
bool PointInTriangle(vec3 &point, vec3 *tri_point[3]);

const int _down_sample = 1;

#include <cstddef>
#include <climits>
extern "C" {
void lich_terrain_vertices(float*,size_t,const void*,float(*)(const void*,int,int));
void lich_terrain_faces(unsigned*,size_t);
void lich_terrain_texture(const float*,size_t,float,float*,float*);
void lich_terrain_doubles(unsigned*,size_t,const vec3*,size_t);
float lich_terrain_alpha(const float*);
void lich_terrain_patches(const float*,size_t,const unsigned*,size_t,const float*,const float*,void*,
                          void(*)(void*,size_t,bool,const int*,size_t));
void lich_terrain_uv(const float*,size_t,const float*,size_t,const unsigned*,const float*,float*);
int lich_terrain_material(const float*);
}
namespace {
struct TerrainBins {
    std::vector<int> regular[6][6],edge[6][6];
};
}

void TextureTerrainModel(Model& model,float size);
void RemoveDoubledTriangles(Model* m);

const float _light_offset = 0.002f;

// Load terrain

const float terrain_size = 500.0;
const float fade_distance = 50.0;
const float fade_mult = 1.0f / fade_distance;

float GetAlpha(const vec3 &v);

namespace { namespace check_TERRAIN_HEIGHTMAP { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, heightmap_)==0, "Check TERRAIN_HEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_SHADER { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, shader)==72, "Check TERRAIN_SHADER offset"); } }
namespace { namespace check_TERRAIN_MODEL_ID { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, model_id)==84, "Check TERRAIN_MODEL_ID offset"); } }
namespace { namespace check_TERRAIN_TERRAIN_PATCHES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, terrain_patches)==88, "Check TERRAIN_TERRAIN_PATCHES offset"); } }
namespace { namespace check_TERRAIN_EDGE_TERRAIN_PATCHES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, edge_terrain_patches)==112, "Check TERRAIN_EDGE_TERRAIN_PATCHES offset"); } }
namespace { namespace check_TERRAIN_DETAIL_OBJECT_SURFACES { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_object_surfaces)==136, "Check TERRAIN_DETAIL_OBJECT_SURFACES offset"); } }
namespace { namespace check_TERRAIN_AVERAGE_COLORS { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, average_colors)==160, "Check TERRAIN_AVERAGE_COLORS offset"); } }
namespace { namespace check_TERRAIN_NORMAL_MAP_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, normal_map_ref)==208, "Check TERRAIN_NORMAL_MAP_REF offset"); } }
namespace { namespace check_TERRAIN_COLOR_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, color_texture_ref)==224, "Check TERRAIN_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_WEIGHT_PERTURB_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, weight_perturb_ref)==240, "Check TERRAIN_WEIGHT_PERTURB_REF offset"); } }
namespace { namespace check_TERRAIN_BAKED_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, baked_texture_ref)==256, "Check TERRAIN_BAKED_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_BAKED_TEXTURE_ASSET { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, baked_texture_asset)==264, "Check TERRAIN_BAKED_TEXTURE_ASSET offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_ref)==280, "Check TERRAIN_DETAIL_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_DETAIL_NORMAL_TEXTURE_REF { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_normal_texture_ref)==284, "Check TERRAIN_DETAIL_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_COLOR { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_color)==288, "Check TERRAIN_DETAIL_TEXTURE_COLOR offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_COLOR_SRGB { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_color_srgb)==312, "Check TERRAIN_DETAIL_TEXTURE_COLOR_SRGB offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_WEIGHTS { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_weights)==336, "Check TERRAIN_DETAIL_TEXTURE_WEIGHTS offset"); } }
namespace { namespace check_TERRAIN_DETAIL_TEXTURE_TINT { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_texture_tint)==352, "Check TERRAIN_DETAIL_TEXTURE_TINT offset"); } }
namespace { namespace check_TERRAIN_WEIGHT_BITMAP { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, weight_bitmap)==368, "Check TERRAIN_WEIGHT_BITMAP offset"); } }
namespace { namespace check_TERRAIN_COLOR_BITMAP { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, color_bitmap)==384, "Check TERRAIN_COLOR_BITMAP offset"); } }
namespace { namespace check_TERRAIN_COLOR_PATH { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, color_path)==400, "Check TERRAIN_COLOR_PATH offset"); } }
namespace { namespace check_TERRAIN_DETAIL_MAPS_INFO { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_maps_info)==432, "Check TERRAIN_DETAIL_MAPS_INFO offset"); } }
namespace { namespace check_TERRAIN_DETAIL_OBJECT_LAYERS { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, detail_object_layers)==456, "Check TERRAIN_DETAIL_OBJECT_LAYERS offset"); } }
namespace { namespace check_TERRAIN_LEVEL_NAME { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, level_name)==480, "Check TERRAIN_LEVEL_NAME offset"); } }
namespace { namespace check_TERRAIN_WEIGHT_MAP_PATH { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, weight_map_path)==512, "Check TERRAIN_WEIGHT_MAP_PATH offset"); } }
namespace { namespace check_TERRAIN_MINIMAL { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, minimal)==80, "Check TERRAIN_MINIMAL offset"); } }
namespace { namespace check_TERRAIN_TERRAIN_TEXTURE_SIZE { using lc_type=Terrain; static_assert(__builtin_offsetof(lc_type, terrain_texture_size)==544, "Check TERRAIN_TERRAIN_TEXTURE_SIZE offset"); } }
namespace { namespace check_HEIGHTMAP_IMAGE_MODSOURCE { using lc_type=HeightmapImage; static_assert(__builtin_offsetof(lc_type, modsource_)==0, "Check HEIGHTMAP_IMAGE_MODSOURCE offset"); } }
namespace { namespace check_TERRAIN_BINS_EDGE { using lc_type=TerrainBins; static_assert(__builtin_offsetof(lc_type, edge)==864, "Check TERRAIN_BINS_EDGE offset"); } }
namespace { namespace check_TERRAIN_BINS_REGULAR { using lc_type=TerrainBins; static_assert(__builtin_offsetof(lc_type, regular)==0, "Check TERRAIN_BINS_REGULAR offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords2)==152, "Check MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_MODEL_FACE_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, face_normals)==104, "Check MODEL_FACE_NORMALS offset"); } }
namespace { namespace check_MODEL_VBO_ENABLED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_enabled)==405, "Check MODEL_VBO_ENABLED offset"); } }
namespace { namespace check_MODEL_TEXEL_DENSITY { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, texel_density)==652, "Check MODEL_TEXEL_DENSITY offset"); } }
namespace { namespace check_MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, average_triangle_edge_length)==656, "Check MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_COLORPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, colorpath)==0, "Check DETAIL_MAP_INFO_COLORPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_NORMALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, normalpath)==32, "Check DETAIL_MAP_INFO_NORMALPATH offset"); } }
namespace { namespace check_BYTE_COLOR_COLOR { using lc_type=ByteColor; static_assert(__builtin_offsetof(lc_type, color)==0, "Check BYTE_COLOR_COLOR offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_VEC2_ENTRIES { using lc_type=vec2; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC2_ENTRIES offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_MATERIALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, materialpath)==64, "Check DETAIL_MAP_INFO_MATERIALPATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OBJ_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, obj_path)==0, "Check DETAIL_OBJECT_LAYER_OBJ_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_WEIGHT_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, weight_path)==32, "Check DETAIL_OBJECT_LAYER_WEIGHT_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_DENSITY { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, density)==64, "Check DETAIL_OBJECT_LAYER_DENSITY offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_TINT_WEIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, tint_weight)==100, "Check DETAIL_OBJECT_LAYER_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_SURFACE_TINT_WEIGHT { using lc_type=DetailObjectSurface; static_assert(__builtin_offsetof(lc_type, tint_weight)==1420, "Check DETAIL_OBJECT_SURFACE_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_NORMAL_CONFORM { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, normal_conform)==68, "Check DETAIL_OBJECT_LAYER_NORMAL_CONFORM offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_embed)==72, "Check DETAIL_OBJECT_LAYER_MIN_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_embed)==76, "Check DETAIL_OBJECT_LAYER_MAX_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_scale)==80, "Check DETAIL_OBJECT_LAYER_MIN_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_scale)==84, "Check DETAIL_OBJECT_LAYER_MAX_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_VIEW_DIST { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, view_dist)==88, "Check DETAIL_OBJECT_LAYER_VIEW_DIST offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_JITTER_DEGREES { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, jitter_degrees)==92, "Check DETAIL_OBJECT_LAYER_JITTER_DEGREES offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OVERBRIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, overbright)==96, "Check DETAIL_OBJECT_LAYER_OVERBRIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_COLLISION_TYPE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, collision_type)==104, "Check DETAIL_OBJECT_LAYER_COLLISION_TYPE offset"); } }
static_assert(std::has_virtual_destructor<Model>::value, "Check Model destruction");
static_assert(
    sizeof(TerrainBins)==1728 &&
    __builtin_offsetof(TerrainBins,regular)==0 &&
    std::is_same<decltype(TerrainBins::regular),std::vector<int>[6][6]>::value &&
    __builtin_offsetof(TerrainBins,edge)==864 &&
    std::is_same<decltype(TerrainBins::edge),std::vector<int>[6][6]>::value, "Check TerrainBins destruction");
static_assert(sizeof(TerrainBins)==1728, "Check terrain_bins defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ByteColor>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec4>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<DetailObjectSurface *>) == 24, "container ABI");
static_assert(sizeof(std::list<Model>) == 24, "container ABI");
static_assert(sizeof(std::set<AssetRef<AverageColor>>) == 48, "container ABI");
static_assert(sizeof(std::vector<DetailMapInfo>) == 24, "container ABI");
static_assert(sizeof(std::vector<DetailObjectLayer>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ByteColor)==3, "Rust element width");
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(sizeof(vec4) == 16, "Element size for vec4");

#include "tree_node.h"

static_assert(sizeof(Model)==704, "Rust element width");
static_assert(sizeof(DetailObjectSurface *)==8, "Rust element width");

static_assert(__builtin_offsetof(AverageColor, color_) == 60, "Check AVERAGE_COLOR_COLOR view");
static_assert(__builtin_offsetof(HeightmapImage, width_) == 4 && sizeof(((HeightmapImage*)nullptr)->width_) == 4, "Check HEIGHTMAP_IMAGE_WIDTH view");
static_assert(__builtin_offsetof(HeightmapImage, checksum_) == 12 && sizeof(((HeightmapImage*)nullptr)->checksum_) == 2, "Check HEIGHTMAP_IMAGE_CHECKSUM view");
static_assert(__builtin_offsetof(HeightmapImage, rel_path_) == 40, "Check HEIGHTMAP_IMAGE_REL_PATH view");

static_assert(sizeof(Terrain)==552 && sizeof(HeightmapImage)==72, "terrain storage");
