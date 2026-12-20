// ABI storage, native library calls and class dispatch for AI/navmesh.
// Game logic lives in ../src/ai/navmesh.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: navmesh.cpp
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
#include "navmesh.h"

#include <Graphics/graphics.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/common.h>
#include <Internal/datemodified.h>
#include <Internal/filesystem.h>

#include <Math/vec3math.h>
#include <Math/vec2math.h>
#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <XML/xml_helper.h>
#include <XML/level_loader.h>

#include <Utility/commonregex.h>
#include <Utility/hash.h>
#include <Utility/strings.h>

#include <Internal/profiler.h>
#include <Internal/path.h>
#include <Internal/config.h>
#include <Internal/zip_util.h>

#include <Asset/Asset/filehash.h>
#include <Version/version.h>
#include <Compat/fileio.h>
#include <UserInput/input.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>
#include <Recast.h>
#include <DetourNavMeshQuery.h>

#include <float.h>
#include <algorithm>
#include <cmath>
#include <string>
#include <vector>
#include <unordered_set>
#include <list>
#include <iostream>

using std::endl;
using std::list;
using std::ofstream;
using std::string;
using std::swap;
using std::vector;

extern Config config;

// So, while developing, we can assume that each new version of the game _might_ involve a code change in the navmesh, it's the conservative assumption.
// static const char* NAVMESH_VERSION = "1";
// #define NAVMESH_VERSION GetBuildVersion()
#define NAVMESH_VERSION "1"

namespace NavMeshTemp {
int compareInt(const void* a, const void* b);

struct SortableVert {
    float coords[3];
    int used_id;
    int true_id;
};

struct IntTuple {
    int val[2];
};

void MergeOverlappingVerts(const float* verts_in, int n_verts_in, const unsigned* tris_in, int n_tris_in, int* tris_out);
}  // namespace NavMeshTemp

void WriteObj(string path,
              vector<float> vertices,
              vector<unsigned> faces);

namespace {
// see http://fgiesen.wordpress.com/2013/02/08/triangle-rasterization-in-practice/
/*
float orient2d(const float *a, const float *b, const float *c) {
    return (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]);
}
*/

struct ColumnEntry {
    int tri;
    int y;
};
}  // namespace

// This function is only for vizualization purpose, it's not used for logic.
void VoxellizeMesh(const vector<unsigned int>& faces, const vector<float>& vertices);

#include <DetourNode.h>
#include <cstddef>
#include "detour_layout.h"
namespace {
static_assert(sizeof(dtPolyRef) == 4 && sizeof(dtStatus) == 4 &&
              DT_SUCCESS == (1u << 30) && DT_PARTIAL_RESULT == (1u << 6) &&
              DT_VERTS_PER_POLYGON == 6 && DT_NULL_LINK == 0xffffffffu,
              "Detour ABI changed");
constexpr int kLichMaxPolys = 256;
struct LichPath {
    float points[kLichMaxPolys][3];
    unsigned char flags[kLichMaxPolys];
    int count, flag_count;
};
struct LichPerimeter {
    float center[3], half_extent[3], points[64][3];
    int count;
};

}

// Sample perimeter positions from the connected playing surface. Tile bounds
// alone include disconnected scenery and can extend well past the last polygon.

namespace { namespace check_NAV_POINT_POS { using lc_type=NavPoint; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check NAV_POINT_POS offset"); } }
namespace { namespace check_NAV_POINT_VALID { using lc_type=NavPoint; static_assert(__builtin_offsetof(lc_type, valid)==12, "Check NAV_POINT_VALID offset"); } }
namespace { namespace check_SORTABLE_VERT_COORDS { using lc_type=NavMeshTemp::SortableVert; static_assert(__builtin_offsetof(lc_type, coords)==0, "Check SORTABLE_VERT_COORDS offset"); } }
namespace { namespace check_INT_TUPLE_VAL { using lc_type=NavMeshTemp::IntTuple; static_assert(__builtin_offsetof(lc_type, val)==0, "Check INT_TUPLE_VAL offset"); } }
namespace { namespace check_SORTABLE_VERT_USED_ID { using lc_type=NavMeshTemp::SortableVert; static_assert(__builtin_offsetof(lc_type, used_id)==12, "Check SORTABLE_VERT_USED_ID offset"); } }
namespace { namespace check_SORTABLE_VERT_TRUE_ID { using lc_type=NavMeshTemp::SortableVert; static_assert(__builtin_offsetof(lc_type, true_id)==16, "Check SORTABLE_VERT_TRUE_ID offset"); } }
namespace { namespace check_NAV_MESH_VERTICES { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, vertices_)==59912, "Check NAV_MESH_VERTICES offset"); } }
namespace { namespace check_NAV_MESH_FACES { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, faces_)==59936, "Check NAV_MESH_FACES offset"); } }
namespace { namespace check_NAV_MESH_NAV_MESH_PARAMETERS { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==59880, "Check NAV_MESH_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_NAV_MESH_GEOM { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, geom_)==352, "Check NAV_MESH_GEOM offset"); } }
namespace { namespace check_NAV_MESH_M_START { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, m_start_)==59984, "Check NAV_MESH_M_START offset"); } }
namespace { namespace check_NAV_MESH_M_END { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, m_end_)==59996, "Check NAV_MESH_M_END offset"); } }
namespace { namespace check_NAV_MESH_PATH_POINTS { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, path_points_)==60008, "Check NAV_MESH_PATH_POINTS offset"); } }
namespace { namespace check_NAV_PATH_WAYPOINTS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, waypoints)==0, "Check NAV_PATH_WAYPOINTS offset"); } }
namespace { namespace check_COLUMN_ENTRY_TRI { using lc_type=ColumnEntry; static_assert(__builtin_offsetof(lc_type, tri)==0, "Check COLUMN_ENTRY_TRI offset"); } }
namespace { namespace check_COLUMN_ENTRY_Y { using lc_type=ColumnEntry; static_assert(__builtin_offsetof(lc_type, y)==4, "Check COLUMN_ENTRY_Y offset"); } }
namespace { namespace check_NAV_MESH_SAMPLE_TILE_MESH { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, sample_tile_mesh_)==8, "Check NAV_MESH_SAMPLE_TILE_MESH offset"); } }
namespace { namespace check_NAV_MESH_LOADED { using lc_type=NavMesh; static_assert(__builtin_offsetof(lc_type, loaded_)==0, "Check NAV_MESH_LOADED offset"); } }
namespace { namespace check_FILE_HASH_ASSET_HASH { using lc_type=FileHashAsset; static_assert(__builtin_offsetof(lc_type, hash)==56, "Check FILE_HASH_ASSET_HASH offset"); } }
namespace { namespace check_DT_MESH_TILE_HEADER { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, header)==8, "Check DT_MESH_TILE_HEADER offset"); } }
namespace { namespace check_DT_POLY_FLAGS { using lc_type=dtPoly; static_assert(__builtin_offsetof(lc_type, flags)==28, "Check DT_POLY_FLAGS offset"); } }
namespace { namespace check_DT_MESH_TILE_POLYS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, polys)==16, "Check DT_MESH_TILE_POLYS offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_NAV_PATH_SUCCESS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, success)==48, "Check NAV_PATH_SUCCESS offset"); } }
namespace { namespace check_LICH_PATH_COUNT { using lc_type=LichPath; static_assert(__builtin_offsetof(lc_type, count)==3328, "Check LICH_PATH_COUNT offset"); } }
namespace { namespace check_LICH_PATH_POINTS { using lc_type=LichPath; static_assert(__builtin_offsetof(lc_type, points)==0, "Check LICH_PATH_POINTS offset"); } }
namespace { namespace check_NAV_PATH_FLAGS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, flags)==24, "Check NAV_PATH_FLAGS offset"); } }
namespace { namespace check_LICH_PATH_FLAGS { using lc_type=LichPath; static_assert(__builtin_offsetof(lc_type, flags)==3072, "Check LICH_PATH_FLAGS offset"); } }
namespace { namespace check_LICH_PATH_FLAG_COUNT { using lc_type=LichPath; static_assert(__builtin_offsetof(lc_type, flag_count)==3332, "Check LICH_PATH_FLAG_COUNT offset"); } }
namespace { namespace check_LICH_PERIMETER_CENTER { using lc_type=LichPerimeter; static_assert(__builtin_offsetof(lc_type, center)==0, "Check LICH_PERIMETER_CENTER offset"); } }
namespace { namespace check_LICH_PERIMETER_HALF_EXTENT { using lc_type=LichPerimeter; static_assert(__builtin_offsetof(lc_type, half_extent)==12, "Check LICH_PERIMETER_HALF_EXTENT offset"); } }
namespace { namespace check_LICH_PERIMETER_COUNT { using lc_type=LichPerimeter; static_assert(__builtin_offsetof(lc_type, count)==792, "Check LICH_PERIMETER_COUNT offset"); } }
namespace { namespace check_LICH_PERIMETER_POINTS { using lc_type=LichPerimeter; static_assert(__builtin_offsetof(lc_type, points)==24, "Check LICH_PERIMETER_POINTS offset"); } }
namespace { namespace check_DT_MESH_HEADER_OFF_MESH_CON_COUNT { using lc_type=dtMeshHeader; static_assert(__builtin_offsetof(lc_type, offMeshConCount)==52, "Check DT_MESH_HEADER_OFF_MESH_CON_COUNT offset"); } }
namespace { namespace check_DT_MESH_TILE_OFF_MESH_CONS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, offMeshCons)==72, "Check DT_MESH_TILE_OFF_MESH_CONS offset"); } }
namespace { namespace check_DT_OFF_MESH_CONNECTION_USER_ID { using lc_type=dtOffMeshConnection; static_assert(__builtin_offsetof(lc_type, userId)==32, "Check DT_OFF_MESH_CONNECTION_USER_ID offset"); } }
namespace { namespace check_DT_OFF_MESH_CONNECTION_POLY { using lc_type=dtOffMeshConnection; static_assert(__builtin_offsetof(lc_type, poly)==28, "Check DT_OFF_MESH_CONNECTION_POLY offset"); } }
static_assert(
    sizeof(NavPath)==56 &&
    __builtin_offsetof(NavPath,waypoints)==0 &&
    std::is_trivially_destructible<decltype(NavPath::waypoints)::value_type>::value &&
    sizeof(decltype(NavPath::waypoints))==24 &&
    alignof(decltype(NavPath::waypoints)::value_type)<=alignof(long double) &&
    __builtin_offsetof(NavPath,flags)==24 &&
    std::is_trivially_destructible<decltype(NavPath::flags)::value_type>::value &&
    sizeof(decltype(NavPath::flags))==24 &&
    alignof(decltype(NavPath::flags)::value_type)<=alignof(long double), "Check NavPath destruction");
static_assert(sizeof(CoreGameModID) == 4, "Global layout of CoreGameModID");
static_assert(std::has_virtual_destructor<BuildContext>::value, "Check BuildContext destruction");
static_assert(sizeof(config) == 168, "Global layout of config");
static_assert(std::has_virtual_destructor<TiXmlDeclaration>::value, "Check TiXmlDeclaration destruction");
static_assert(std::has_virtual_destructor<TiXmlElement>::value, "Check TiXmlElement destruction");
static_assert(std::has_virtual_destructor<TiXmlText>::value, "Check TiXmlText destruction");
static_assert(std::has_virtual_destructor<rcContext>::value, "Check rcContext destruction");
static_assert(sizeof(g_frame_timer_cpu_zones) == 1, "Global layout of g_frame_timer_cpu_zones");
static_assert(sizeof(FrameTimerCpuZone)==4 && __builtin_offsetof(FrameTimerCpuZone, depth)==0, "CPU timer depth");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<vec2>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<vec2>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::list<ColumnEntry>)==24, "Rust element width");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");
static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");
static_assert(sizeof(vec2) == 8, "Element size for vec2");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

static_assert(sizeof(ColumnEntry)==8, "Rust element width");
static_assert(sizeof(vec3) == 12 && alignof(vec3) <= 16 &&
              std::is_trivially_copy_constructible<vec3>::value && std::is_trivially_destructible<vec3>::value);

static_assert(sizeof(NavMeshParameters) == 28 && std::is_trivially_copyable<NavMeshParameters>::value, "Rust value assignment");

static_assert(__builtin_offsetof(ExpandedZipFile, num_entries) == 24 && sizeof(((ExpandedZipFile*)nullptr)->num_entries) == 4, "Check EXPANDED_ZIP_FILE_NUM_ENTRIES view");
static_assert(__builtin_offsetof(TileMesh, m_ctx) == 160 && sizeof(((TileMesh*)nullptr)->m_ctx) == 8, "Check TILE_MESH_M_CTX view");
static_assert(__builtin_offsetof(TileMesh, m_navQuery) == 184 && sizeof(((TileMesh*)nullptr)->m_navQuery) == 8, "Check TILE_MESH_M_NAV_QUERY view");

static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value, "Rust allocation layout");
static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value && std::is_trivially_default_constructible<int>::value, "Rust allocation layout");
static_assert(sizeof(NavMeshTemp::SortableVert) == 20 && std::is_trivially_destructible<NavMeshTemp::SortableVert>::value && std::is_trivially_default_constructible<NavMeshTemp::SortableVert>::value, "Rust allocation layout");
static_assert(sizeof(NavMeshTemp::IntTuple) == 8 && std::is_trivially_destructible<NavMeshTemp::IntTuple>::value && std::is_trivially_default_constructible<NavMeshTemp::IntTuple>::value, "Rust allocation layout");
static_assert(sizeof(NavMeshTemp::SortableVert) == 20 && std::is_trivially_destructible<NavMeshTemp::SortableVert>::value, "Rust allocation layout");
static_assert(sizeof(NavMeshTemp::IntTuple) == 8 && std::is_trivially_destructible<NavMeshTemp::IntTuple>::value, "Rust allocation layout");

static_assert(sizeof(NavPath) == 56, "Rust construction layout");
static_assert(sizeof(std::vector<vec2>[2]) == 48, "Rust construction layout");
static_assert(__builtin_offsetof(dtPoly, areaAndtype) == 31, "Detour polygon type byte");

static_assert(sizeof(NavPath)==56 && __builtin_offsetof(NavPath,flags)==24 && __builtin_offsetof(NavPath,success)==48);

static_assert(sizeof(TiXmlText)==112 && TiXmlNode::TINYXML_TEXT==4 &&
    offsetof(TiXmlNode,value)==56 && offsetof(TiXmlText,cdata)==104, "TinyXML text layout");
