// ABI storage, native library calls and class dispatch for Graphics/modelsurfacewalker.
// Game logic lives in ../src/graphics/modelsurfacewalker.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: modelsurfacewalker.cpp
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
#include "modelsurfacewalker.h"

#include <cstddef>
static_assert(sizeof(MSWTriInfo)==28 && sizeof(WalkLine)==28 && sizeof(SWresults)==8, "surface record sizes");

namespace { namespace check_MSW_TRI_INFO_NEIGHBORS { using lc_type=MSWTriInfo; static_assert(__builtin_offsetof(lc_type, neighbors)==0, "Check MSW_TRI_INFO_NEIGHBORS offset"); } }
namespace { namespace check_MSW_TRI_INFO_EDGE_LENGTH { using lc_type=MSWTriInfo; static_assert(__builtin_offsetof(lc_type, edge_length)==12, "Check MSW_TRI_INFO_EDGE_LENGTH offset"); } }
namespace { namespace check_MSW_TRI_INFO_EDGE_SWAPPED { using lc_type=MSWTriInfo; static_assert(__builtin_offsetof(lc_type, edge_swapped)==24, "Check MSW_TRI_INFO_EDGE_SWAPPED offset"); } }
namespace { namespace check_SURFACE_WALKER_ON_EDGE { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, on_edge)==0, "Check SURFACE_WALKER_ON_EDGE offset"); } }
namespace { namespace check_SURFACE_WALKER_TRI { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, tri)==4, "Check SURFACE_WALKER_TRI offset"); } }
namespace { namespace check_SURFACE_WALKER_LAST_TRI { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, last_tri)==8, "Check SURFACE_WALKER_LAST_TRI offset"); } }
namespace { namespace check_SURFACE_WALKER_POS { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, pos)==12, "Check SURFACE_WALKER_POS offset"); } }
namespace { namespace check_SURFACE_WALKER_DELAY { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, delay)==28, "Check SURFACE_WALKER_DELAY offset"); } }
namespace { namespace check_S_WRESULTS_DIST_MOVED { using lc_type=SWresults; static_assert(__builtin_offsetof(lc_type, dist_moved)==0, "Check S_WRESULTS_DIST_MOVED offset"); } }
namespace { namespace check_S_WRESULTS_AT_POINT { using lc_type=SWresults; static_assert(__builtin_offsetof(lc_type, at_point)==4, "Check S_WRESULTS_AT_POINT offset"); } }
namespace { namespace check_VEC2_ENTRIES { using lc_type=vec2; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC2_ENTRIES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_MODEL_SURFACE_WALKER_TRI_INFO { using lc_type=ModelSurfaceWalker; static_assert(__builtin_offsetof(lc_type, tri_info)==0, "Check MODEL_SURFACE_WALKER_TRI_INFO offset"); } }
namespace { namespace check_WALK_LINE_TRI { using lc_type=WalkLine; static_assert(__builtin_offsetof(lc_type, tri)==0, "Check WALK_LINE_TRI offset"); } }
namespace { namespace check_WALK_LINE_START { using lc_type=WalkLine; static_assert(__builtin_offsetof(lc_type, start)==4, "Check WALK_LINE_START offset"); } }
namespace { namespace check_WALK_LINE_END { using lc_type=WalkLine; static_assert(__builtin_offsetof(lc_type, end)==16, "Check WALK_LINE_END offset"); } }
