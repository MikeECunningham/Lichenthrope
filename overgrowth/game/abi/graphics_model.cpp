// ABI storage, native library calls and class dispatch for Graphics/model.
// Game logic lives in ../src/graphics/model.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: model.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This class loads and displays models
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
#include "model.h"

#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/drawbatch.h>

#include <Internal/collisiondetection.h>
#include <Internal/checksum.h>
#include <Internal/common.h>
#include <Internal/datemodified.h>
#include <Internal/stopwatch.h>
#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>

#include <Math/vec2.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/overgrowth_geometry.h>

#include <Compat/filepath.h>
#include <Asset/Asset/image_sampler.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Main/engine.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <cmath>
#include <set>

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

namespace {
}  // namespace

static_assert(sizeof(Model) == 704 && sizeof(VBOContainer) == 20);

#include <cstddef>
static_assert(sizeof(vec3)==3*sizeof(float) && alignof(vec3)==alignof(float) &&
              sizeof(unsigned)==4 && offsetof(vec3,entries)==0, "Check mesh.rs layout");

namespace {
struct BorrowedMesh {
    const float* positions; size_t count;
    const unsigned* faces; size_t triangles;
    const float* tex; size_t uv_count;
};
}

extern "C" {
float lich_mesh_measure(const BorrowedMesh*,bool);
void lich_mesh_bounds(float*,size_t,bool,float*,float*,float*);
float lich_mesh_radius(const float*,size_t,const float*);
void lich_mesh_normals(const BorrowedMesh*,vec3*,float*,bool);
void lich_mesh_tangents(const BorrowedMesh*,const float*,size_t,float*,float*);
int lich_mesh_hit(const BorrowedMesh*,const vec3*,size_t,const float*,float,const float*,const float*,float*,float*);
size_t lich_mesh_compact(unsigned*,size_t);
void lich_mesh_back_to_front(unsigned*,size_t,const float*,size_t,const float*);
}

float StaticCalcTexelDensity(const std::vector<float>& vertices, const std::vector<float>& uv,
                             const std::vector<unsigned>& faces);
float StaticCalcAverageTriangleEdge(const std::vector<unsigned>& faces,const std::vector<float>& vertices);

struct ObjFileStats {
    int num_normal;
    int num_tex;
    int num_vert;
    int num_face;
    int objects;  // Number of objects specified in the file, for this game this should only be 1
};

bool GetObjFileStats(std::string rel_path, ObjFileStats &stats, bool file_necessary);

struct TempModel {
    std::vector<GLfloat> vertices;
    std::vector<GLfloat> tangents;
    std::vector<GLfloat> bitangents;
    std::vector<GLfloat> normals;
    std::vector<GLfloat> tex_coords;
    std::vector<GLfloat> tex_coords2;
    std::vector<GLuint> vert_indices;
    std::vector<GLuint> tex_indices;
    std::vector<GLuint> tex_indices2;
    std::vector<GLuint> norm_indices;
    unsigned int vc, nc, tc, fc;
};

void LoadTempModel(std::string rel_path, TempModel &temp, const ObjFileStats &obj_stats);

void LoadSecondUVs(std::string name, TempModel &temp, const ObjFileStats &obj_stats);



struct AuxVertData {
    std::vector<int> verts;
    vec3 total_aux;
};

struct ChildHit {
    float time;
    bool hit;
    int child;
};

class ChildHitCompare {
   public:
    bool operator()(const ChildHit &a, const ChildHit &b);
};

// Check a line against the model for collision

namespace {
struct VertInfo {
    static const int NUM_VERT_INFO_ENTRIES = 8;
    float entries[NUM_VERT_INFO_ENTRIES];
    int old_id;
};

}  // namespace

struct VertData {
    int cache_pos;
    float score;
    unsigned not_added_triangles;
};

struct TriData {
    bool added;
    float score;
    unsigned verts[3];
};

const unsigned _vertex_cache_size = 32;

// Based on http://home.comcast.net/~tom_forsyth/papers/fast_vert_cache_opt.html
float FindVertexScore(VertData *vertex_data);

struct edge {
    int vert_id[2];
};

class TriScoreSorter {
   public:
    bool operator()(const TriData &a, const TriData &b);
};

namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, normals)==32, "Check MODEL_NORMALS offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords2)==152, "Check MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_MODEL_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tangents)==56, "Check MODEL_TANGENTS offset"); } }
namespace { namespace check_MODEL_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bitangents)==80, "Check MODEL_BITANGENTS offset"); } }
namespace { namespace check_MODEL_AUX { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, aux)==176, "Check MODEL_AUX offset"); } }
namespace { namespace check_MODEL_BONE_WEIGHTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_weights)==224, "Check MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_MODEL_BONE_IDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_ids)==248, "Check MODEL_BONE_IDS offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_ENABLED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_enabled)==405, "Check MODEL_VBO_ENABLED offset"); } }
namespace { namespace check_MODEL_TEXEL_DENSITY { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, texel_density)==652, "Check MODEL_TEXEL_DENSITY offset"); } }
namespace { namespace check_MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, average_triangle_edge_length)==656, "Check MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH offset"); } }
namespace { namespace check_MODEL_FACE_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, face_normals)==104, "Check MODEL_FACE_NORMALS offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_CHECKSUM { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, checksum)==406, "Check MODEL_CHECKSUM offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_MODEL_CENTER_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, center_coords)==392, "Check MODEL_CENTER_COORDS offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_MODEL_BOUNDING_SPHERE_ORIGIN { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bounding_sphere_origin)==636, "Check MODEL_BOUNDING_SPHERE_ORIGIN offset"); } }
namespace { namespace check_MODEL_BOUNDING_SPHERE_RADIUS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bounding_sphere_radius)==648, "Check MODEL_BOUNDING_SPHERE_RADIUS offset"); } }
namespace { namespace check_MODEL_PRECOLLAPSE_VERT_REORDER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, precollapse_vert_reorder)==592, "Check MODEL_PRECOLLAPSE_VERT_REORDER offset"); } }
namespace { namespace check_MODEL_OPTIMIZE_VERT_REORDER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, optimize_vert_reorder)==568, "Check MODEL_OPTIMIZE_VERT_REORDER offset"); } }
namespace { namespace check_MODEL_PATH { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, path)==664, "Check MODEL_PATH offset"); } }
namespace { namespace check_MODEL_PRECOLLAPSE_NUM_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, precollapse_num_vertices)==616, "Check MODEL_PRECOLLAPSE_NUM_VERTICES offset"); } }
namespace { namespace check_MODEL_TEX_TRANSFORM_VEC { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_transform_vec)==272, "Check MODEL_TEX_TRANSFORM_VEC offset"); } }
namespace { namespace check_MODEL_MORPH_TRANSFORM_VEC { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, morph_transform_vec)==296, "Check MODEL_MORPH_TRANSFORM_VEC offset"); } }
namespace { namespace check_MODEL_IMAGE_SAMPLERS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, image_samplers)==320, "Check MODEL_IMAGE_SAMPLERS offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_normals)==428, "Check MODEL_VBO_NORMALS offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_VBO_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tangents)==448, "Check MODEL_VBO_TANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_bitangents)==468, "Check MODEL_VBO_BITANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords2)==508, "Check MODEL_VBO_TEX_COORDS2 offset"); } }
namespace { namespace check_MODEL_VBO_AUX { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_aux)==528, "Check MODEL_VBO_AUX offset"); } }
namespace { namespace check_BORROWED_MESH_POSITIONS { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, positions)==0, "Check BORROWED_MESH_POSITIONS offset"); } }
namespace { namespace check_BORROWED_MESH_COUNT { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, count)==8, "Check BORROWED_MESH_COUNT offset"); } }
namespace { namespace check_BORROWED_MESH_FACES { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, faces)==16, "Check BORROWED_MESH_FACES offset"); } }
namespace { namespace check_BORROWED_MESH_TRIANGLES { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, triangles)==24, "Check BORROWED_MESH_TRIANGLES offset"); } }
namespace { namespace check_BORROWED_MESH_TEX { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, tex)==32, "Check BORROWED_MESH_TEX offset"); } }
namespace { namespace check_BORROWED_MESH_UV_COUNT { using lc_type=BorrowedMesh; static_assert(__builtin_offsetof(lc_type, uv_count)==40, "Check BORROWED_MESH_UV_COUNT offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_OBJ_FILE_STATS_NUM_NORMAL { using lc_type=ObjFileStats; static_assert(__builtin_offsetof(lc_type, num_normal)==0, "Check OBJ_FILE_STATS_NUM_NORMAL offset"); } }
namespace { namespace check_OBJ_FILE_STATS_NUM_TEX { using lc_type=ObjFileStats; static_assert(__builtin_offsetof(lc_type, num_tex)==4, "Check OBJ_FILE_STATS_NUM_TEX offset"); } }
namespace { namespace check_OBJ_FILE_STATS_NUM_VERT { using lc_type=ObjFileStats; static_assert(__builtin_offsetof(lc_type, num_vert)==8, "Check OBJ_FILE_STATS_NUM_VERT offset"); } }
namespace { namespace check_OBJ_FILE_STATS_NUM_FACE { using lc_type=ObjFileStats; static_assert(__builtin_offsetof(lc_type, num_face)==12, "Check OBJ_FILE_STATS_NUM_FACE offset"); } }
namespace { namespace check_OBJ_FILE_STATS_OBJECTS { using lc_type=ObjFileStats; static_assert(__builtin_offsetof(lc_type, objects)==16, "Check OBJ_FILE_STATS_OBJECTS offset"); } }
namespace { namespace check_TEMP_MODEL_VERTICES { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check TEMP_MODEL_VERTICES offset"); } }
namespace { namespace check_TEMP_MODEL_NORMALS { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, normals)==72, "Check TEMP_MODEL_NORMALS offset"); } }
namespace { namespace check_TEMP_MODEL_TANGENTS { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tangents)==24, "Check TEMP_MODEL_TANGENTS offset"); } }
namespace { namespace check_TEMP_MODEL_BITANGENTS { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, bitangents)==48, "Check TEMP_MODEL_BITANGENTS offset"); } }
namespace { namespace check_TEMP_MODEL_TEX_COORDS { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tex_coords)==96, "Check TEMP_MODEL_TEX_COORDS offset"); } }
namespace { namespace check_TEMP_MODEL_TEX_COORDS2 { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tex_coords2)==120, "Check TEMP_MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_TEMP_MODEL_VERT_INDICES { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, vert_indices)==144, "Check TEMP_MODEL_VERT_INDICES offset"); } }
namespace { namespace check_TEMP_MODEL_TEX_INDICES { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tex_indices)==168, "Check TEMP_MODEL_TEX_INDICES offset"); } }
namespace { namespace check_TEMP_MODEL_NORM_INDICES { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, norm_indices)==216, "Check TEMP_MODEL_NORM_INDICES offset"); } }
namespace { namespace check_TEMP_MODEL_FC { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, fc)==252, "Check TEMP_MODEL_FC offset"); } }
namespace { namespace check_TEMP_MODEL_NC { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, nc)==244, "Check TEMP_MODEL_NC offset"); } }
namespace { namespace check_TEMP_MODEL_TC { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tc)==248, "Check TEMP_MODEL_TC offset"); } }
namespace { namespace check_TEMP_MODEL_VC { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, vc)==240, "Check TEMP_MODEL_VC offset"); } }
namespace { namespace check_TEMP_MODEL_TEX_INDICES2 { using lc_type=TempModel; static_assert(__builtin_offsetof(lc_type, tex_indices2)==192, "Check TEMP_MODEL_TEX_INDICES2 offset"); } }
namespace { namespace check_MODEL_MODSOURCE { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, modsource_)==696, "Check MODEL_MODSOURCE offset"); } }
namespace { namespace check_MODEL_USE_TANGENT { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, use_tangent)==620, "Check MODEL_USE_TANGENT offset"); } }
namespace { namespace check_AUX_VERT_DATA_VERTS { using lc_type=AuxVertData; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check AUX_VERT_DATA_VERTS offset"); } }
namespace { namespace check_AUX_VERT_DATA_TOTAL_AUX { using lc_type=AuxVertData; static_assert(__builtin_offsetof(lc_type, total_aux)==24, "Check AUX_VERT_DATA_TOTAL_AUX offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const vec3, AuxVertData>; static_assert(__builtin_offsetof(lc_type, second)==16, "Check PAIR_SECOND offset"); } }
namespace { namespace check_CHILD_HIT_TIME { using lc_type=ChildHit; static_assert(__builtin_offsetof(lc_type, time)==0, "Check CHILD_HIT_TIME offset"); } }
namespace { namespace check_VERT_INFO_ENTRIES { using lc_type=VertInfo; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VERT_INFO_ENTRIES offset"); } }
namespace { namespace check_VERT_INFO_OLD_ID { using lc_type=VertInfo; static_assert(__builtin_offsetof(lc_type, old_id)==32, "Check VERT_INFO_OLD_ID offset"); } }
namespace { namespace check_VERT_DATA_NOT_ADDED_TRIANGLES { using lc_type=VertData; static_assert(__builtin_offsetof(lc_type, not_added_triangles)==8, "Check VERT_DATA_NOT_ADDED_TRIANGLES offset"); } }
namespace { namespace check_VERT_DATA_CACHE_POS { using lc_type=VertData; static_assert(__builtin_offsetof(lc_type, cache_pos)==0, "Check VERT_DATA_CACHE_POS offset"); } }
namespace { namespace check_TRI_DATA_VERTS { using lc_type=TriData; static_assert(__builtin_offsetof(lc_type, verts)==8, "Check TRI_DATA_VERTS offset"); } }
namespace { namespace check_VERT_DATA_SCORE { using lc_type=VertData; static_assert(__builtin_offsetof(lc_type, score)==4, "Check VERT_DATA_SCORE offset"); } }
namespace { namespace check_TRI_DATA_SCORE { using lc_type=TriData; static_assert(__builtin_offsetof(lc_type, score)==4, "Check TRI_DATA_SCORE offset"); } }
namespace { namespace check_TRI_DATA_ADDED { using lc_type=TriData; static_assert(__builtin_offsetof(lc_type, added)==0, "Check TRI_DATA_ADDED offset"); } }
static_assert(sizeof(TempModel)==256, "Check temp_model defaults");
static_assert(std::has_virtual_destructor<Model>::value, "Check Model destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<TriData>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VertData>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VertInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec2>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec4>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, VertexLayout>) == 48, "container ABI");
static_assert(sizeof(std::map<vec3, AuxVertData>) == 48, "container ABI");
static_assert(sizeof(std::vector<VertInfo>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(TriData)==20, "Rust element width");
static_assert(sizeof(VertData)==12, "Rust element width");
static_assert(sizeof(VertInfo)==36, "Rust element width");
static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(vec4) == 16, "Element size for vec4");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::map<float, std::vector<int>>>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::vector<int>>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::vector<int>>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::map<float, std::map<float, std::vector<int>>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<float, std::map<float, std::vector<int>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<float, std::map<float, std::vector<int>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::map<float, std::vector<int>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<float, std::vector<int>>>::Node)==64 && sizeof(lc::TreeLayout<std::map<float, std::vector<int>>>::Value)==32 && __builtin_offsetof(lc::TreeLayout<std::map<float, std::vector<int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(VertexLayout)==96,"Engine record layout");

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

static_assert(sizeof(TempModel)==256 && offsetof(TempModel,vc)==240, "Mesh reader arrays");

static_assert(sizeof(AuxVertData)==40 && offsetof(AuxVertData,total_aux)==24);
