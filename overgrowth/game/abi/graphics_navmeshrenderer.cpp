// ABI storage, native library calls and class dispatch for Graphics/navmeshrenderer.
// Game logic lives in ../src/graphics/navmeshrenderer.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: navmeshrenderer.cpp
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
#include "navmeshrenderer.h"

#include <Graphics/camera.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <Math/overgrowth_geometry.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Memory/allocation.h>
#include <AI/mesh_loader_obj.h>
#include <AI/navmesh.h>
#include <Logging/logdata.h>




namespace { namespace check_NAV_MESH_RENDERER_UPDATED_NAV_MESH { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, updated_nav_mesh_)==0, "Check NAV_MESH_RENDERER_UPDATED_NAV_MESH offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_NAV_MESH { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, nav_mesh_)==8, "Check NAV_MESH_RENDERER_NAV_MESH offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_COLLISION_MESH_VERTICES { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, collision_mesh_vertices_)==16, "Check NAV_MESH_RENDERER_COLLISION_MESH_VERTICES offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_COLLISION_MESH_FACES { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, collision_mesh_faces_)==36, "Check NAV_MESH_RENDERER_COLLISION_MESH_FACES offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_NAVMESH_VERTICES { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, navmesh_vertices_)==56, "Check NAV_MESH_RENDERER_NAVMESH_VERTICES offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_NAVMESH_EDGES { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, navmesh_edges_)==76, "Check NAV_MESH_RENDERER_NAVMESH_EDGES offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_NAVMESH_THICK_EDGES { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, navmesh_thick_edges_)==96, "Check NAV_MESH_RENDERER_NAVMESH_THICK_EDGES offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_NAV_MESH_VISIBLE { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, nav_mesh_visible_)==116, "Check NAV_MESH_RENDERER_NAV_MESH_VISIBLE offset"); } }
namespace { namespace check_NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE { using lc_type=NavMeshRenderer; static_assert(__builtin_offsetof(lc_type, collision_mesh_visible_)==117, "Check NAV_MESH_RENDERER_COLLISION_MESH_VISIBLE offset"); } }
namespace { namespace check_DT_MESH_TILE_HEADER { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, header)==8, "Check DT_MESH_TILE_HEADER offset"); } }
namespace { namespace check_DT_MESH_HEADER_OFF_MESH_CON_COUNT { using lc_type=dtMeshHeader; static_assert(__builtin_offsetof(lc_type, offMeshConCount)==52, "Check DT_MESH_HEADER_OFF_MESH_CON_COUNT offset"); } }
namespace { namespace check_DT_MESH_TILE_OFF_MESH_CONS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, offMeshCons)==72, "Check DT_MESH_TILE_OFF_MESH_CONS offset"); } }
namespace { namespace check_DT_MESH_HEADER_POLY_COUNT { using lc_type=dtMeshHeader; static_assert(__builtin_offsetof(lc_type, polyCount)==24, "Check DT_MESH_HEADER_POLY_COUNT offset"); } }
namespace { namespace check_DT_MESH_TILE_POLYS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, polys)==16, "Check DT_MESH_TILE_POLYS offset"); } }
namespace { namespace check_DT_MESH_TILE_DETAIL_MESHES { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, detailMeshes)==40, "Check DT_MESH_TILE_DETAIL_MESHES offset"); } }
namespace { namespace check_DT_POLY_DETAIL_TRI_COUNT { using lc_type=dtPolyDetail; static_assert(__builtin_offsetof(lc_type, triCount)==9, "Check DT_POLY_DETAIL_TRI_COUNT offset"); } }
namespace { namespace check_DT_MESH_TILE_DETAIL_TRIS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, detailTris)==56, "Check DT_MESH_TILE_DETAIL_TRIS offset"); } }
namespace { namespace check_DT_POLY_DETAIL_TRI_BASE { using lc_type=dtPolyDetail; static_assert(__builtin_offsetof(lc_type, triBase)==4, "Check DT_POLY_DETAIL_TRI_BASE offset"); } }
namespace { namespace check_DT_POLY_VERT_COUNT { using lc_type=dtPoly; static_assert(__builtin_offsetof(lc_type, vertCount)==30, "Check DT_POLY_VERT_COUNT offset"); } }
namespace { namespace check_DT_MESH_TILE_VERTS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, verts)==24, "Check DT_MESH_TILE_VERTS offset"); } }
namespace { namespace check_DT_POLY_VERTS { using lc_type=dtPoly; static_assert(__builtin_offsetof(lc_type, verts)==4, "Check DT_POLY_VERTS offset"); } }
namespace { namespace check_DT_MESH_TILE_DETAIL_VERTS { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, detailVerts)==48, "Check DT_MESH_TILE_DETAIL_VERTS offset"); } }
namespace { namespace check_DT_POLY_DETAIL_VERT_BASE { using lc_type=dtPolyDetail; static_assert(__builtin_offsetof(lc_type, vertBase)==0, "Check DT_POLY_DETAIL_VERT_BASE offset"); } }
namespace { namespace check_DT_POLY_NEIS { using lc_type=dtPoly; static_assert(__builtin_offsetof(lc_type, neis)==16, "Check DT_POLY_NEIS offset"); } }

static_assert(sizeof(NavMeshRenderer)==120,"Rust NavMeshRenderer");
