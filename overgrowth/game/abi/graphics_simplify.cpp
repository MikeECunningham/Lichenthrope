// ABI storage, native library calls and class dispatch for Graphics/simplify.
// Game logic lives in ../src/graphics/simplify.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: simplify.cpp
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
#include "simplify.hpp"

#include <Graphics/halfedge.h>
#include <Graphics/model.h>
#include <Logging/logdata.h>
#include <Wrappers/glm.h>

#include <algorithm>
#include <list>
#include <vector>
#include <set>

using namespace WOLFIRE_SIMPLIFY;

namespace {
struct TextureEdge {
    int id[2];
    bool swapped;
};
/*
bool EdgeCompare(TextureEdge &a, TextureEdge &b){
    if(a.id[0] != b.id[0]){
        return a.id[0] < b.id[0];
    } else {
        return a.id[1] < b.id[1];
    }
}
*/
struct EdgeCollapseRecord {
    int vert[2];
    float pos;
};

class VertTris {
   public:
    void Initialize(const std::vector<float> &vertices, const std::vector<int> &vert_indices);

    // Get number of tris that include vertex
    inline int NumTrisConnectedToVert(int i) const;

    // Get array of tris that include vertex
    // The int is the index of vert_indices, so the tri
    // id is really vert_tris[i]%3
    inline const int *GetTrisConnectedToVert(int i) const;

   private:
    std::vector<int> num_vert_tris;
    std::vector<int> vert_tris;
    std::vector<int> vert_tris_index;
};
}  // namespace

namespace {
struct TexSort {
    glm::vec2 coord;
    int old_index;
    int old_id;
};

struct VertSort {
    glm::vec3 coord;
    int old_index;
    int old_id;
};

}  // namespace

namespace { namespace check_VERT_TRIS_NUM_VERT_TRIS { using lc_type=VertTris; static_assert(__builtin_offsetof(lc_type, num_vert_tris)==0, "Check VERT_TRIS_NUM_VERT_TRIS offset"); } }
namespace { namespace check_VERT_TRIS_VERT_TRIS_INDEX { using lc_type=VertTris; static_assert(__builtin_offsetof(lc_type, vert_tris_index)==48, "Check VERT_TRIS_VERT_TRIS_INDEX offset"); } }
namespace { namespace check_VERT_TRIS_VERT_TRIS { using lc_type=VertTris; static_assert(__builtin_offsetof(lc_type, vert_tris)==24, "Check VERT_TRIS_VERT_TRIS offset"); } }
namespace { namespace check_TEX_SORT_COORD { using lc_type=TexSort; static_assert(__builtin_offsetof(lc_type, coord)==0, "Check TEX_SORT_COORD offset"); } }
namespace { namespace check_VERT_SORT_COORD { using lc_type=VertSort; static_assert(__builtin_offsetof(lc_type, coord)==0, "Check VERT_SORT_COORD offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERTICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check SIMPLIFY_MODEL_VERTICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERT_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vert_indices)==48, "Check SIMPLIFY_MODEL_VERT_INDICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_TEX_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, tex_indices)==72, "Check SIMPLIFY_MODEL_TEX_INDICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_VERTICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check SIMPLIFY_MODEL_INPUT_VERTICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_TEX_COORDS { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, tex_coords)==24, "Check SIMPLIFY_MODEL_INPUT_TEX_COORDS offset"); } }
namespace { namespace check_VERT_SORT_OLD_INDEX { using lc_type=VertSort; static_assert(__builtin_offsetof(lc_type, old_index)==12, "Check VERT_SORT_OLD_INDEX offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_OLD_VERT_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, old_vert_id)==48, "Check SIMPLIFY_MODEL_INPUT_OLD_VERT_ID offset"); } }
namespace { namespace check_VERT_SORT_OLD_ID { using lc_type=VertSort; static_assert(__builtin_offsetof(lc_type, old_id)==16, "Check VERT_SORT_OLD_ID offset"); } }
namespace { namespace check_TEX_SORT_OLD_INDEX { using lc_type=TexSort; static_assert(__builtin_offsetof(lc_type, old_index)==8, "Check TEX_SORT_OLD_INDEX offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_OLD_TEX_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, old_tex_id)==72, "Check SIMPLIFY_MODEL_INPUT_OLD_TEX_ID offset"); } }
namespace { namespace check_TEX_SORT_OLD_ID { using lc_type=TexSort; static_assert(__builtin_offsetof(lc_type, old_id)==12, "Check TEX_SORT_OLD_ID offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_OLD_VERT_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, old_vert_id)==96, "Check SIMPLIFY_MODEL_OLD_VERT_ID offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_TEX_COORDS { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, tex_coords)==24, "Check SIMPLIFY_MODEL_TEX_COORDS offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_OLD_TEX_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, old_tex_id)==120, "Check SIMPLIFY_MODEL_OLD_TEX_ID offset"); } }
namespace { namespace check_HALF_EDGE_VERT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, vert)==0, "Check HALF_EDGE_VERT offset"); } }
namespace { namespace check_HALF_EDGE_TEX { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, tex)==8, "Check HALF_EDGE_TEX offset"); } }
namespace { namespace check_HALF_EDGE_NEXT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, next)==32, "Check HALF_EDGE_NEXT offset"); } }
namespace { namespace check_HALF_EDGE_PREV { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, prev)==40, "Check HALF_EDGE_PREV offset"); } }
namespace { namespace check_HALF_EDGE_TWIN { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, twin)==24, "Check HALF_EDGE_TWIN offset"); } }
namespace { namespace check_HALF_EDGE_ERR { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, err)==16, "Check HALF_EDGE_ERR offset"); } }
namespace { namespace check_HALF_EDGE_ID { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, id)==48, "Check HALF_EDGE_ID offset"); } }
namespace { namespace check_HALF_EDGE_VALID { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, valid)==52, "Check HALF_EDGE_VALID offset"); } }
namespace { namespace check_HALF_EDGE_POS { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, pos)==20, "Check HALF_EDGE_POS offset"); } }
namespace { namespace check_HALF_EDGE_NODE_EDGE { using lc_type=HalfEdgeNode; static_assert(__builtin_offsetof(lc_type, edge)==0, "Check HALF_EDGE_NODE_EDGE offset"); } }
namespace { namespace check_HALF_EDGE_HANDLE { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, handle)==56, "Check HALF_EDGE_HANDLE offset"); } }
namespace { namespace check_PARENT_RECORD_ID { using lc_type=WOLFIRE_SIMPLIFY::ParentRecord; static_assert(__builtin_offsetof(lc_type, id)==0, "Check PARENT_RECORD_ID offset"); } }
namespace { namespace check_PARENT_RECORD_WEIGHT { using lc_type=WOLFIRE_SIMPLIFY::ParentRecord; static_assert(__builtin_offsetof(lc_type, weight)==4, "Check PARENT_RECORD_WEIGHT offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MORPH_MODEL_MODEL { using lc_type=WOLFIRE_SIMPLIFY::MorphModel; static_assert(__builtin_offsetof(lc_type, model)==0, "Check MORPH_MODEL_MODEL offset"); } }
namespace { namespace check_MORPH_MODEL_VERT_TARGET { using lc_type=WOLFIRE_SIMPLIFY::MorphModel; static_assert(__builtin_offsetof(lc_type, vert_target)==144, "Check MORPH_MODEL_VERT_TARGET offset"); } }
namespace { namespace check_MORPH_MODEL_TEX_TARGET { using lc_type=WOLFIRE_SIMPLIFY::MorphModel; static_assert(__builtin_offsetof(lc_type, tex_target)==168, "Check MORPH_MODEL_TEX_TARGET offset"); } }
static_assert(
    sizeof(VertTris)==72 &&
    __builtin_offsetof(VertTris,num_vert_tris)==0 &&
    std::is_trivially_destructible<decltype(VertTris::num_vert_tris)::value_type>::value &&
    sizeof(decltype(VertTris::num_vert_tris))==24 &&
    alignof(decltype(VertTris::num_vert_tris)::value_type)<=alignof(long double) &&
    __builtin_offsetof(VertTris,vert_tris)==24 &&
    std::is_trivially_destructible<decltype(VertTris::vert_tris)::value_type>::value &&
    sizeof(decltype(VertTris::vert_tris))==24 &&
    alignof(decltype(VertTris::vert_tris)::value_type)<=alignof(long double) &&
    __builtin_offsetof(VertTris,vert_tris_index)==48 &&
    std::is_trivially_destructible<decltype(VertTris::vert_tris_index)::value_type>::value &&
    sizeof(decltype(VertTris::vert_tris_index))==24 &&
    alignof(decltype(VertTris::vert_tris_index)::value_type)<=alignof(long double), "Check VertTris destruction");
static_assert(
    sizeof(WOLFIRE_SIMPLIFY::SimplifyModelInput)==96 &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,vertices)==0 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,tex_coords)==24 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,old_vert_id)==48 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,old_tex_id)==72 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id)::value_type)<=alignof(long double), "Check WOLFIRE_SIMPLIFY::SimplifyModelInput destruction");
static_assert(sizeof(WOLFIRE_SIMPLIFY::SimplifyModelInput)==96, "Check simplify_model_input defaults");
static_assert(sizeof(WOLFIRE_SIMPLIFY::SimplifyModel)==144, "Check simplify_model defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<HalfEdge>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<TexSort>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VertSort>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<glm::detail::tmat4x4<float>>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<HalfEdge>) == 24, "container ABI");
static_assert(sizeof(std::vector<glm::detail::tmat4x4<float>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(HalfEdge)==64, "Rust element width");
static_assert(sizeof(TexSort)==16, "Rust element width");
static_assert(sizeof(VertSort)==20, "Rust element width");
static_assert(sizeof(glm::detail::tmat4x4<float>)==64, "Rust element width");
static_assert(sizeof(std::list<WOLFIRE_SIMPLIFY::ParentRecord>)==24, "Rust element width");
static_assert(sizeof(std::set<HalfEdge *>)==48, "Rust element width");

static_assert(sizeof(HalfEdge) == 64 && std::is_trivially_copyable<HalfEdge>::value, "Rust value assignment");

static_assert(sizeof(HalfEdge) == 64, "Rust construction layout");
static_assert(sizeof(VertTris) == 72, "Rust construction layout");

static_assert(sizeof(std::_Rb_tree_node<HalfEdgeNode>)==40 && sizeof(HalfEdgeNode)==8 &&
    sizeof(HalfEdgeNodeHeap)==48 && offsetof(HalfEdge,err)==16 && sizeof(HalfEdge)==64, "Edge cost queue layout");
