// ABI storage, native library calls and class dispatch for Graphics/csg.
// Game logic lives in ../src/graphics/csg.rs.
#include "support.h"
extern "C" void lich_graphics_csg_rust_initialize_vec3d_vec3d_2(void*);
//-----------------------------------------------------------------------------
//           Name: csg.cpp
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
#include "csg.h"

#include <Graphics/model.h>
#include <Graphics/models.h>
#include <Graphics/pxdebugdraw.h>

#include <Math/enginemath.h>
#include <Math/vec2math.h>

#include <Physics/bulletworld.h>
#include <Memory/allocation.h>
#include <Logging/logdata.h>
#include <Utility/compiler_macros.h>

#include <opengl.h>

#include <algorithm>
#include <vector>

namespace Test {
struct HalfEdge {
    int points[2];
    HalfEdge *twin, *next;
};

struct HalfEdgeSort {
    HalfEdge *edge;
    int id;
};

bool operator<(const HalfEdgeSort &a, const HalfEdgeSort &b);

struct Edge {
    int points[2];
};

bool operator<(const Edge &a, const Edge &b);

bool operator!=(const Edge &a, const Edge &b);
}  // namespace Test

namespace {
/*
float orient2d(const float *a, const float *b, const float *c) {
    return (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]);
}
*/

struct TriangleEdge {
    int points[2];
    int tri;
};

/*
bool operator<(const TriangleEdge& a, const TriangleEdge &b){
    if(a.points[0] == b.points[0]){
        return a.points[1] < b.points[1];
    } else {
        return a.points[0] < b.points[0];
    }
}
*/

typedef std::pair<int, int> TriNeighbor;

/*
bool operator<(const TriNeighbor& a, const TriNeighbor& b){
    return a.first < b.first;
}
*/

struct TriNeighborInfo {
    std::vector<TriNeighbor> tri_neighbors;
    std::vector<int> num_tri_neighbors;
    std::vector<int> tri_neighbor_index;
};

struct vec3d {
    double entries[3];
    vec3d(double val);
    vec3d() {lich_graphics_csg_rust_initialize_vec3d_vec3d_2(lc::pointer(this));}
    double &operator[](int which);
    const double &operator[](int which) const;
};

struct TriIntersect {
    std::pair<int, int> edge_id[2];
    vec3d true_intersect[2];
    bool valid;
};

struct TriIntersectInfo {
    int tris[2];
    TriIntersect tri_intersect;
};

typedef std::pair<double, int> EdgeAngleSort;

/*
bool operator<(const EdgeAngleSort &a, const EdgeAngleSort &b) {
    return a.first < b.first;
}
*/

struct vec2d {
    double entries[2];
    double &operator[](int which);
    const double &operator[](int which) const;
};

struct TrianglePoint {
    vec2d flat_coord;
    vec3d coord;
    vec3d norm;
    vec3d bary;
    int id;
    bool on_edge[3];
    enum Side {
        OUTSIDE,
        EDGE,
        INSIDE,
        UNKNOWN
    };
    Side side;
};

struct TriIntersectionShape {
    ShapeDisposalData sdd;
    std::vector<double> vertices;
    std::vector<float> vertices_float;
    std::vector<int> faces;
    btGImpactMeshShape *gimpact_shape;
    btCollisionObject col_obj;
};

struct VertSorter {
    double coord[3];
    int old_id;
    int merge_target;
};

struct LabeledEdge {
    int points[3];
    TrianglePoint::Side side;
    vec3d norm;
    int id;
    int tri;
};

struct TriIntersectOutput {
    std::vector<int> *faces_to_remove;
    std::vector<double> *new_bary;
    std::vector<double> *new_vertices;
    std::vector<int> *new_vert_tri_points;
    std::vector<int> *new_faces;
    std::vector<TrianglePoint::Side> *new_triangle_sides;
};

struct MergeDist {
    double dist;
    int point[2];
};

}  // namespace

namespace { namespace check_HALF_EDGE_SORT_EDGE { using lc_type=Test::HalfEdgeSort; static_assert(__builtin_offsetof(lc_type, edge)==0, "Check HALF_EDGE_SORT_EDGE offset"); } }
namespace { namespace check_HALF_EDGE_POINTS { using lc_type=Test::HalfEdge; static_assert(__builtin_offsetof(lc_type, points)==0, "Check HALF_EDGE_POINTS offset"); } }
namespace { namespace check_EDGE_POINTS { using lc_type=Test::Edge; static_assert(__builtin_offsetof(lc_type, points)==0, "Check EDGE_POINTS offset"); } }
namespace { namespace check_TRIANGLE_EDGE_POINTS { using lc_type=TriangleEdge; static_assert(__builtin_offsetof(lc_type, points)==0, "Check TRIANGLE_EDGE_POINTS offset"); } }
namespace { namespace check_TRI_NEIGHBOR_INFO_TRI_NEIGHBORS { using lc_type=TriNeighborInfo; static_assert(__builtin_offsetof(lc_type, tri_neighbors)==0, "Check TRI_NEIGHBOR_INFO_TRI_NEIGHBORS offset"); } }
namespace { namespace check_TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS { using lc_type=TriNeighborInfo; static_assert(__builtin_offsetof(lc_type, num_tri_neighbors)==24, "Check TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS offset"); } }
namespace { namespace check_TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX { using lc_type=TriNeighborInfo; static_assert(__builtin_offsetof(lc_type, tri_neighbor_index)==48, "Check TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX offset"); } }
namespace { namespace check_TRIANGLE_EDGE_TRI { using lc_type=TriangleEdge; static_assert(__builtin_offsetof(lc_type, tri)==8, "Check TRIANGLE_EDGE_TRI offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_VEC3D_ENTRIES { using lc_type=vec3d; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3D_ENTRIES offset"); } }
namespace { namespace check_TRI_INTERSECT_INFO_TRIS { using lc_type=TriIntersectInfo; static_assert(__builtin_offsetof(lc_type, tris)==0, "Check TRI_INTERSECT_INFO_TRIS offset"); } }
namespace { namespace check_TRI_INTERSECT_VALID { using lc_type=TriIntersect; static_assert(__builtin_offsetof(lc_type, valid)==64, "Check TRI_INTERSECT_VALID offset"); } }
namespace { namespace check_TRI_INTERSECT_EDGE_ID { using lc_type=TriIntersect; static_assert(__builtin_offsetof(lc_type, edge_id)==0, "Check TRI_INTERSECT_EDGE_ID offset"); } }
namespace { namespace check_TRI_INTERSECT_TRUE_INTERSECT { using lc_type=TriIntersect; static_assert(__builtin_offsetof(lc_type, true_intersect)==16, "Check TRI_INTERSECT_TRUE_INTERSECT offset"); } }
namespace { namespace check_VEC2D_ENTRIES { using lc_type=vec2d; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC2D_ENTRIES offset"); } }
namespace { namespace check_TRIANGLE_POINT_FLAT_COORD { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, flat_coord)==0, "Check TRIANGLE_POINT_FLAT_COORD offset"); } }
namespace { namespace check_VERT_SORTER_COORD { using lc_type=VertSorter; static_assert(__builtin_offsetof(lc_type, coord)==0, "Check VERT_SORTER_COORD offset"); } }
namespace { namespace check_VERT_SORTER_OLD_ID { using lc_type=VertSorter; static_assert(__builtin_offsetof(lc_type, old_id)==24, "Check VERT_SORTER_OLD_ID offset"); } }
namespace { namespace check_VERT_SORTER_MERGE_TARGET { using lc_type=VertSorter; static_assert(__builtin_offsetof(lc_type, merge_target)==28, "Check VERT_SORTER_MERGE_TARGET offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_VERTICES { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, vertices)==40, "Check TRI_INTERSECTION_SHAPE_VERTICES offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_FACES { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, faces)==88, "Check TRI_INTERSECTION_SHAPE_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_VERTICES_FLOAT { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, vertices_float)==64, "Check TRI_INTERSECTION_SHAPE_VERTICES_FLOAT offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_SDD { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, sdd)==0, "Check TRI_INTERSECTION_SHAPE_SDD offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_GIMPACT_SHAPE { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, gimpact_shape)==112, "Check TRI_INTERSECTION_SHAPE_GIMPACT_SHAPE offset"); } }
namespace { namespace check_TRI_INTERSECTION_SHAPE_COL_OBJ { using lc_type=TriIntersectionShape; static_assert(__builtin_offsetof(lc_type, col_obj)==120, "Check TRI_INTERSECTION_SHAPE_COL_OBJ offset"); } }
namespace { namespace check_LABELED_EDGE_POINTS { using lc_type=LabeledEdge; static_assert(__builtin_offsetof(lc_type, points)==0, "Check LABELED_EDGE_POINTS offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_FACES_TO_REMOVE { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, faces_to_remove)==0, "Check TRI_INTERSECT_OUTPUT_FACES_TO_REMOVE offset"); } }
namespace { namespace check_TRIANGLE_POINT_BARY { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, bary)==64, "Check TRIANGLE_POINT_BARY offset"); } }
namespace { namespace check_TRIANGLE_POINT_COORD { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, coord)==16, "Check TRIANGLE_POINT_COORD offset"); } }
namespace { namespace check_TRIANGLE_POINT_ID { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, id)==88, "Check TRIANGLE_POINT_ID offset"); } }
namespace { namespace check_TRIANGLE_POINT_ON_EDGE { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, on_edge)==92, "Check TRIANGLE_POINT_ON_EDGE offset"); } }
namespace { namespace check_TRIANGLE_POINT_SIDE { using lc_type=TrianglePoint; static_assert(__builtin_offsetof(lc_type, side)==96, "Check TRIANGLE_POINT_SIDE offset"); } }
namespace { namespace check_TRI_INTERSECT_INFO_TRI_INTERSECT { using lc_type=TriIntersectInfo; static_assert(__builtin_offsetof(lc_type, tri_intersect)==8, "Check TRI_INTERSECT_INFO_TRI_INTERSECT offset"); } }
namespace { namespace check_LABELED_EDGE_SIDE { using lc_type=LabeledEdge; static_assert(__builtin_offsetof(lc_type, side)==12, "Check LABELED_EDGE_SIDE offset"); } }
namespace { namespace check_LABELED_EDGE_NORM { using lc_type=LabeledEdge; static_assert(__builtin_offsetof(lc_type, norm)==16, "Check LABELED_EDGE_NORM offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<double, int>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<double, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_NEW_BARY { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, new_bary)==8, "Check TRI_INTERSECT_OUTPUT_NEW_BARY offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_NEW_VERTICES { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, new_vertices)==16, "Check TRI_INTERSECT_OUTPUT_NEW_VERTICES offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_NEW_VERT_TRI_POINTS { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, new_vert_tri_points)==24, "Check TRI_INTERSECT_OUTPUT_NEW_VERT_TRI_POINTS offset"); } }
namespace { namespace check_LABELED_EDGE_TRI { using lc_type=LabeledEdge; static_assert(__builtin_offsetof(lc_type, tri)==44, "Check LABELED_EDGE_TRI offset"); } }
namespace { namespace check_LABELED_EDGE_ID { using lc_type=LabeledEdge; static_assert(__builtin_offsetof(lc_type, id)==40, "Check LABELED_EDGE_ID offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_NEW_FACES { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, new_faces)==32, "Check TRI_INTERSECT_OUTPUT_NEW_FACES offset"); } }
namespace { namespace check_TRI_INTERSECT_OUTPUT_NEW_TRIANGLE_SIDES { using lc_type=TriIntersectOutput; static_assert(__builtin_offsetof(lc_type, new_triangle_sides)==40, "Check TRI_INTERSECT_OUTPUT_NEW_TRIANGLE_SIDES offset"); } }
namespace { namespace check_MERGE_DIST_POINT { using lc_type=MergeDist; static_assert(__builtin_offsetof(lc_type, point)==8, "Check MERGE_DIST_POINT offset"); } }
namespace { namespace check_MERGE_DIST_DIST { using lc_type=MergeDist; static_assert(__builtin_offsetof(lc_type, dist)==0, "Check MERGE_DIST_DIST offset"); } }
namespace { namespace check_CSG_MODEL_INFO_FACES { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, faces)==0, "Check CSG_MODEL_INFO_FACES offset"); } }
namespace { namespace check_CSG_RESULT_INDICES { using lc_type=CSGResult; static_assert(__builtin_offsetof(lc_type, indices)==0, "Check CSG_RESULT_INDICES offset"); } }
namespace { namespace check_CSG_MODEL_INFO_VERTS { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, verts)==24, "Check CSG_MODEL_INFO_VERTS offset"); } }
namespace { namespace check_CSG_RESULT_VERTS { using lc_type=CSGResult; static_assert(__builtin_offsetof(lc_type, verts)==72, "Check CSG_RESULT_VERTS offset"); } }
namespace { namespace check_CSG_MODEL_INFO_TEX_COORDS { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, tex_coords)==48, "Check CSG_MODEL_INFO_TEX_COORDS offset"); } }
namespace { namespace check_CSG_MODEL_INFO_TEX_COORDS2 { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, tex_coords2)==72, "Check CSG_MODEL_INFO_TEX_COORDS2 offset"); } }
namespace { namespace check_CSG_RESULT_BARY { using lc_type=CSGResult; static_assert(__builtin_offsetof(lc_type, bary)==48, "Check CSG_RESULT_BARY offset"); } }
namespace { namespace check_CSG_RESULT_VERT_ID { using lc_type=CSGResult; static_assert(__builtin_offsetof(lc_type, vert_id)==24, "Check CSG_RESULT_VERT_ID offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords2)==152, "Check MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_MODEL_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, normals)==32, "Check MODEL_NORMALS offset"); } }
namespace { namespace check_MODEL_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tangents)==56, "Check MODEL_TANGENTS offset"); } }
namespace { namespace check_MODEL_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bitangents)==80, "Check MODEL_BITANGENTS offset"); } }
namespace { namespace check_MODEL_FACE_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, face_normals)==104, "Check MODEL_FACE_NORMALS offset"); } }
namespace { namespace check_MESH_COLLISION_CALLBACK_TRI_PAIRS { using lc_type=MeshCollisionCallback; static_assert(__builtin_offsetof(lc_type, tri_pairs)==24, "Check MESH_COLLISION_CALLBACK_TRI_PAIRS offset"); } }
namespace { namespace check_CSG_RESULT_COMBINED_RESULT { using lc_type=CSGResultCombined; static_assert(__builtin_offsetof(lc_type, result)==0, "Check CSG_RESULT_COMBINED_RESULT offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
static_assert(
    sizeof(TriNeighborInfo)==72 &&
    __builtin_offsetof(TriNeighborInfo,tri_neighbors)==0 &&
    std::is_trivially_destructible<decltype(TriNeighborInfo::tri_neighbors)::value_type>::value &&
    sizeof(decltype(TriNeighborInfo::tri_neighbors))==24 &&
    alignof(decltype(TriNeighborInfo::tri_neighbors)::value_type)<=alignof(long double) &&
    __builtin_offsetof(TriNeighborInfo,num_tri_neighbors)==24 &&
    std::is_trivially_destructible<decltype(TriNeighborInfo::num_tri_neighbors)::value_type>::value &&
    sizeof(decltype(TriNeighborInfo::num_tri_neighbors))==24 &&
    alignof(decltype(TriNeighborInfo::num_tri_neighbors)::value_type)<=alignof(long double) &&
    __builtin_offsetof(TriNeighborInfo,tri_neighbor_index)==48 &&
    std::is_trivially_destructible<decltype(TriNeighborInfo::tri_neighbor_index)::value_type>::value &&
    sizeof(decltype(TriNeighborInfo::tri_neighbor_index))==24 &&
    alignof(decltype(TriNeighborInfo::tri_neighbor_index)::value_type)<=alignof(long double), "Check TriNeighborInfo destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<LabeledEdge>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MergeDist>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<TriIntersectInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<TriangleEdge>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<TrianglePoint::Side>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<TrianglePoint>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VertSorter>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::pair<double, int>>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3d>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<LabeledEdge>) == 24, "container ABI");
static_assert(sizeof(std::vector<MergeDist>) == 24, "container ABI");
static_assert(sizeof(std::vector<TriIntersectInfo>) == 24, "container ABI");
static_assert(sizeof(std::vector<TriangleEdge>) == 24, "container ABI");
static_assert(sizeof(std::vector<TrianglePoint>) == 24, "container ABI");
static_assert(sizeof(std::vector<VertSorter>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<double, int>>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3d>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(LabeledEdge)==48, "Rust element width");
static_assert(sizeof(MergeDist)==16, "Rust element width");
static_assert(sizeof(TriIntersectInfo)==80, "Rust element width");
static_assert(sizeof(TriangleEdge)==12, "Rust element width");
static_assert(sizeof(TrianglePoint)==104, "Rust element width");
static_assert(sizeof(TrianglePoint::Side)==4, "Rust element width");
static_assert(sizeof(VertSorter)==32, "Rust element width");
static_assert(sizeof(double) == 8, "Element size for double");
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(sizeof(std::pair<double, int>)==16, "Rust element width");
static_assert(sizeof(std::pair<int, int>)==8, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(vec3d)==24, "Rust element width");

static_assert(sizeof(vec2d) == 16 && std::is_trivially_copyable<vec2d>::value, "Rust value assignment");
static_assert(sizeof(vec3d) == 24 && std::is_trivially_copyable<vec3d>::value, "Rust value assignment");

static_assert(sizeof(TriNeighborInfo) == 72, "Rust construction layout");
static_assert(sizeof(std::vector<int>[2]) == 48, "Rust construction layout");
static_assert(sizeof(std::vector<double>[2]) == 48, "Rust construction layout");
static_assert(sizeof(std::vector<TrianglePoint::Side>[2]) == 48, "Rust construction layout");

static_assert(sizeof(vec3d)==24 && std::is_trivially_destructible<vec3d>::value, "Rust fixed array layout");

static_assert(sizeof(TrianglePoint)==104 && sizeof(LabeledEdge)==48 && sizeof(TriIntersect)==72 &&
    sizeof(TriIntersectInfo)==80 && sizeof(TriIntersectionShape)==496 && sizeof(btCollisionObject)==376 &&
    sizeof(ShapeDisposalData)==40 && offsetof(TriIntersectionShape,col_obj)==120, "CSG operand layout");
