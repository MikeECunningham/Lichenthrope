// ABI storage, native library calls and class dispatch for Graphics/halfedge.
// Game logic lives in ../src/graphics/halfedge.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: halfedge.cpp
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
#include "halfedge.h"

#include <Graphics/simplify.hpp>

using namespace WOLFIRE_SIMPLIFY;


// Sort half edges with sorted vert lists, so pairs end up next to one another
// Warning: This might not swap the contents fully enough for general use.


namespace { namespace check_HALF_EDGE_NODE_EDGE { using lc_type=HalfEdgeNode; static_assert(__builtin_offsetof(lc_type, edge)==0, "Check HALF_EDGE_NODE_EDGE offset"); } }
namespace { namespace check_HALF_EDGE_ERR { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, err)==16, "Check HALF_EDGE_ERR offset"); } }
namespace { namespace check_HALF_EDGE_VERT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, vert)==0, "Check HALF_EDGE_VERT offset"); } }
namespace { namespace check_HALF_EDGE_VALID { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, valid)==52, "Check HALF_EDGE_VALID offset"); } }
namespace { namespace check_HALF_EDGE_HANDLE { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, handle)==56, "Check HALF_EDGE_HANDLE offset"); } }
namespace { namespace check_HALF_EDGE_NEXT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, next)==32, "Check HALF_EDGE_NEXT offset"); } }
namespace { namespace check_HALF_EDGE_TWIN { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, twin)==24, "Check HALF_EDGE_TWIN offset"); } }
namespace { namespace check_HALF_EDGE_PREV { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, prev)==40, "Check HALF_EDGE_PREV offset"); } }
namespace { namespace check_HALF_EDGE_TEX { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, tex)==8, "Check HALF_EDGE_TEX offset"); } }
namespace { namespace check_PARENT_RECORD_WEIGHT { using lc_type=WOLFIRE_SIMPLIFY::ParentRecord; static_assert(__builtin_offsetof(lc_type, weight)==4, "Check PARENT_RECORD_WEIGHT offset"); } }
namespace { namespace check_HALF_EDGE_POS { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, pos)==20, "Check HALF_EDGE_POS offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERT_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vert_indices)==48, "Check SIMPLIFY_MODEL_VERT_INDICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_TEX_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, tex_indices)==72, "Check SIMPLIFY_MODEL_TEX_INDICES offset"); } }
namespace { namespace check_HALF_EDGE_ID { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, id)==48, "Check HALF_EDGE_ID offset"); } }
namespace { namespace check_EDGE_SORTABLE_VERTS { using lc_type=EdgeSortable; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check EDGE_SORTABLE_VERTS offset"); } }
namespace { namespace check_VERT_SORTABLE_VERT { using lc_type=VertSortable; static_assert(__builtin_offsetof(lc_type, vert)==0, "Check VERT_SORTABLE_VERT offset"); } }

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::set<HalfEdge *>>::Node)==40 && sizeof(lc::TreeLayout<std::set<HalfEdge *>>::Value)==8, "Rust Tree node");
