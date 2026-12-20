// ABI storage, native library calls and class dispatch for AI/tilemesh.
// Game logic lives in ../src/ai/tilemesh.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: tilemesh.cpp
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
#define _USE_MATH_DEFINES

#include "tilemesh.h"

#include <AI/input_geom.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Compat/fileio.h>
#include <GUI/widgetframework.h>

#include <Recast.h>
#include <DetourNavMesh.h>
#include <DetourNavMeshBuilder.h>

#include <math.h>
#include <stdio.h>
#include <string.h>
#include <iomanip>
#include <iostream>

#ifdef WIN32
#define snprintf _snprintf
#endif

using std::endl;
using std::pair;
using std::string;



// Detour owns its tile storage. Rust validates the source before allocation,
// then calls back in stream order to preserve link order and salt values.
#include <vector>
static_assert(sizeof(dtNavMeshParams)==28 && sizeof(dtTileRef)==4 && sizeof(dtMeshHeader)==100 &&
              DT_NAVMESH_VERSION==7 && sizeof(dtPoly)==32 && sizeof(dtLink)==12 &&
              sizeof(dtPolyDetail)==12 && sizeof(dtBVNode)==16 && sizeof(dtOffMeshConnection)==36,
              "Review nav_tiles.rs against the new Detour tile layout");

// Analyze the mesh and flag each vertex if it belongs to a watertight mesh
// island that must be filled in.
// This method no longer seems necessary since i updated recast, as the functions don't exist.
// A search for the function name online doesn't return anything, and the
// new reference implementation has no mention of a mesh filling.
/*
static bool* GetVertsNeedFillFromMesh(const rcMeshLoaderObj* mesh){
    const int nverts = mesh->getVertCount();
    const int ntris = mesh->getTriCount();
    const int* tris = mesh->getTris();

    bool *verts_fill = new bool[nverts];
    memset(verts_fill, false, sizeof(bool)*nverts);
    rcGetVertsNeedFill(tris, ntris, verts_fill);
    return verts_fill;
}
*/

namespace { namespace check_TILE_MESH_M_KEEP_INTER_RESULTS { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_keepInterResults)==8, "Check TILE_MESH_M_KEEP_INTER_RESULTS offset"); } }
namespace { namespace check_TILE_MESH_M_BUILD_ALL { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_buildAll)==9, "Check TILE_MESH_M_BUILD_ALL offset"); } }
namespace { namespace check_TILE_MESH_M_TOTAL_BUILD_TIME_MS { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_totalBuildTimeMs)==12, "Check TILE_MESH_M_TOTAL_BUILD_TIME_MS offset"); } }
namespace { namespace check_TILE_MESH_M_TRIAREAS { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_triareas)==16, "Check TILE_MESH_M_TRIAREAS offset"); } }
namespace { namespace check_TILE_MESH_M_SOLID { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_solid)==24, "Check TILE_MESH_M_SOLID offset"); } }
namespace { namespace check_TILE_MESH_M_CHF { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_chf)==32, "Check TILE_MESH_M_CHF offset"); } }
namespace { namespace check_TILE_MESH_M_CSET { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_cset)==40, "Check TILE_MESH_M_CSET offset"); } }
namespace { namespace check_TILE_MESH_M_PMESH { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_pmesh)==48, "Check TILE_MESH_M_PMESH offset"); } }
namespace { namespace check_TILE_MESH_M_DMESH { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_dmesh)==56, "Check TILE_MESH_M_DMESH offset"); } }
namespace { namespace check_TILE_MESH_M_MAX_TILES { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_maxTiles)==260, "Check TILE_MESH_M_MAX_TILES offset"); } }
namespace { namespace check_TILE_MESH_M_MAX_POLYS_PER_TILE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_maxPolysPerTile)==264, "Check TILE_MESH_M_MAX_POLYS_PER_TILE offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_SIZE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileSize)==268, "Check TILE_MESH_M_TILE_SIZE offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_BUILD_TIME { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileBuildTime)==300, "Check TILE_MESH_M_TILE_BUILD_TIME offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_MEM_USAGE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileMemUsage)==304, "Check TILE_MESH_M_TILE_MEM_USAGE offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_TRI_COUNT { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileTriCount)==308, "Check TILE_MESH_M_TILE_TRI_COUNT offset"); } }
namespace { namespace check_TILE_MESH_M_USE_EXPLICIT_BOUNDERIES { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_use_explicit_bounderies)==312, "Check TILE_MESH_M_USE_EXPLICIT_BOUNDERIES offset"); } }
namespace { namespace check_TILE_MESH_M_NAV_QUERY { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_navQuery)==184, "Check TILE_MESH_M_NAV_QUERY offset"); } }
namespace { namespace check_TILE_MESH_M_CROWD { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_crowd)==192, "Check TILE_MESH_M_CROWD offset"); } }
namespace { namespace check_TILE_MESH_M_NAV_MESH { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_navMesh)==176, "Check TILE_MESH_M_NAV_MESH offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_BMIN { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileBmin)==276, "Check TILE_MESH_M_TILE_BMIN offset"); } }
namespace { namespace check_TILE_MESH_M_TILE_BMAX { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_tileBmax)==288, "Check TILE_MESH_M_TILE_BMAX offset"); } }
namespace { namespace check_TILE_MESH_M_REGION_MIN_SIZE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_regionMinSize)==228, "Check TILE_MESH_M_REGION_MIN_SIZE offset"); } }
namespace { namespace check_TILE_MESH_M_REGION_MERGE_SIZE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_regionMergeSize)==232, "Check TILE_MESH_M_REGION_MERGE_SIZE offset"); } }
namespace { namespace check_TILE_MESH_M_MONOTONE_PARTITIONING { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_monotonePartitioning)==236, "Check TILE_MESH_M_MONOTONE_PARTITIONING offset"); } }
namespace { namespace check_TILE_MESH_M_EDGE_MAX_LEN { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_edgeMaxLen)==240, "Check TILE_MESH_M_EDGE_MAX_LEN offset"); } }
namespace { namespace check_TILE_MESH_M_EDGE_MAX_ERROR { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_edgeMaxError)==244, "Check TILE_MESH_M_EDGE_MAX_ERROR offset"); } }
namespace { namespace check_TILE_MESH_M_VERTS_PER_POLY { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_vertsPerPoly)==248, "Check TILE_MESH_M_VERTS_PER_POLY offset"); } }
namespace { namespace check_TILE_MESH_M_DETAIL_SAMPLE_DIST { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_detailSampleDist)==252, "Check TILE_MESH_M_DETAIL_SAMPLE_DIST offset"); } }
namespace { namespace check_TILE_MESH_M_DETAIL_SAMPLE_MAX_ERROR { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_detailSampleMaxError)==256, "Check TILE_MESH_M_DETAIL_SAMPLE_MAX_ERROR offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_CELL_SIZE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_cellSize)==4, "Check NAV_MESH_PARAMETERS_M_CELL_SIZE offset"); } }
namespace { namespace check_TILE_MESH_M_CELL_SIZE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_cellSize)==204, "Check TILE_MESH_M_CELL_SIZE offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_CELL_HEIGHT { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_cellHeight)==8, "Check NAV_MESH_PARAMETERS_M_CELL_HEIGHT offset"); } }
namespace { namespace check_TILE_MESH_M_CELL_HEIGHT { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_cellHeight)==208, "Check TILE_MESH_M_CELL_HEIGHT offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_HEIGHT { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentHeight)==12, "Check NAV_MESH_PARAMETERS_M_AGENT_HEIGHT offset"); } }
namespace { namespace check_TILE_MESH_M_AGENT_HEIGHT { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_agentHeight)==212, "Check TILE_MESH_M_AGENT_HEIGHT offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_RADIUS { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentRadius)==16, "Check NAV_MESH_PARAMETERS_M_AGENT_RADIUS offset"); } }
namespace { namespace check_TILE_MESH_M_AGENT_RADIUS { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_agentRadius)==216, "Check TILE_MESH_M_AGENT_RADIUS offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentMaxClimb)==20, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB offset"); } }
namespace { namespace check_TILE_MESH_M_AGENT_MAX_CLIMB { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_agentMaxClimb)==220, "Check TILE_MESH_M_AGENT_MAX_CLIMB offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentMaxSlope)==24, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE offset"); } }
namespace { namespace check_TILE_MESH_M_AGENT_MAX_SLOPE { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_agentMaxSlope)==224, "Check TILE_MESH_M_AGENT_MAX_SLOPE offset"); } }
namespace { namespace check_DT_MESH_TILE_HEADER { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, header)==8, "Check DT_MESH_TILE_HEADER offset"); } }
namespace { namespace check_DT_MESH_TILE_DATA_SIZE { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, dataSize)==88, "Check DT_MESH_TILE_DATA_SIZE offset"); } }
namespace { namespace check_DT_MESH_TILE_DATA { using lc_type=dtMeshTile; static_assert(__builtin_offsetof(lc_type, data)==80, "Check DT_MESH_TILE_DATA offset"); } }
namespace { namespace check_TILE_MESH_M_GEOM { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_geom)==168, "Check TILE_MESH_M_GEOM offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<vec3, vec3>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_DT_NAV_MESH_PARAMS_ORIG { using lc_type=dtNavMeshParams; static_assert(__builtin_offsetof(lc_type, orig)==0, "Check DT_NAV_MESH_PARAMS_ORIG offset"); } }
namespace { namespace check_DT_NAV_MESH_PARAMS_TILE_WIDTH { using lc_type=dtNavMeshParams; static_assert(__builtin_offsetof(lc_type, tileWidth)==12, "Check DT_NAV_MESH_PARAMS_TILE_WIDTH offset"); } }
namespace { namespace check_DT_NAV_MESH_PARAMS_TILE_HEIGHT { using lc_type=dtNavMeshParams; static_assert(__builtin_offsetof(lc_type, tileHeight)==16, "Check DT_NAV_MESH_PARAMS_TILE_HEIGHT offset"); } }
namespace { namespace check_DT_NAV_MESH_PARAMS_MAX_TILES { using lc_type=dtNavMeshParams; static_assert(__builtin_offsetof(lc_type, maxTiles)==20, "Check DT_NAV_MESH_PARAMS_MAX_TILES offset"); } }
namespace { namespace check_DT_NAV_MESH_PARAMS_MAX_POLYS { using lc_type=dtNavMeshParams; static_assert(__builtin_offsetof(lc_type, maxPolys)==24, "Check DT_NAV_MESH_PARAMS_MAX_POLYS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<vec3, vec3>; static_assert(__builtin_offsetof(lc_type, second)==12, "Check PAIR_SECOND offset"); } }
namespace { namespace check_TILE_MESH_M_CFG { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_cfg)==64, "Check TILE_MESH_M_CFG offset"); } }
namespace { namespace check_RC_CONFIG_CS { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, cs)==16, "Check RC_CONFIG_CS offset"); } }
namespace { namespace check_RC_CONFIG_CH { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, ch)==20, "Check RC_CONFIG_CH offset"); } }
namespace { namespace check_RC_CONFIG_WALKABLE_SLOPE_ANGLE { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, walkableSlopeAngle)==48, "Check RC_CONFIG_WALKABLE_SLOPE_ANGLE offset"); } }
namespace { namespace check_RC_CONFIG_WALKABLE_HEIGHT { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, walkableHeight)==52, "Check RC_CONFIG_WALKABLE_HEIGHT offset"); } }
namespace { namespace check_RC_CONFIG_WALKABLE_CLIMB { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, walkableClimb)==56, "Check RC_CONFIG_WALKABLE_CLIMB offset"); } }
namespace { namespace check_RC_CONFIG_WALKABLE_RADIUS { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, walkableRadius)==60, "Check RC_CONFIG_WALKABLE_RADIUS offset"); } }
namespace { namespace check_RC_CONFIG_MAX_EDGE_LEN { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, maxEdgeLen)==64, "Check RC_CONFIG_MAX_EDGE_LEN offset"); } }
namespace { namespace check_RC_CONFIG_MAX_SIMPLIFICATION_ERROR { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, maxSimplificationError)==68, "Check RC_CONFIG_MAX_SIMPLIFICATION_ERROR offset"); } }
namespace { namespace check_RC_CONFIG_MIN_REGION_AREA { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, minRegionArea)==72, "Check RC_CONFIG_MIN_REGION_AREA offset"); } }
namespace { namespace check_RC_CONFIG_MERGE_REGION_AREA { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, mergeRegionArea)==76, "Check RC_CONFIG_MERGE_REGION_AREA offset"); } }
namespace { namespace check_RC_CONFIG_MAX_VERTS_PER_POLY { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, maxVertsPerPoly)==80, "Check RC_CONFIG_MAX_VERTS_PER_POLY offset"); } }
namespace { namespace check_RC_CONFIG_TILE_SIZE { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, tileSize)==8, "Check RC_CONFIG_TILE_SIZE offset"); } }
namespace { namespace check_RC_CONFIG_BORDER_SIZE { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, borderSize)==12, "Check RC_CONFIG_BORDER_SIZE offset"); } }
namespace { namespace check_RC_CONFIG_WIDTH { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, width)==0, "Check RC_CONFIG_WIDTH offset"); } }
namespace { namespace check_RC_CONFIG_HEIGHT { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, height)==4, "Check RC_CONFIG_HEIGHT offset"); } }
namespace { namespace check_RC_CONFIG_DETAIL_SAMPLE_DIST { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, detailSampleDist)==84, "Check RC_CONFIG_DETAIL_SAMPLE_DIST offset"); } }
namespace { namespace check_RC_CONFIG_DETAIL_SAMPLE_MAX_ERROR { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, detailSampleMaxError)==88, "Check RC_CONFIG_DETAIL_SAMPLE_MAX_ERROR offset"); } }
namespace { namespace check_RC_CONFIG_BMIN { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, bmin)==24, "Check RC_CONFIG_BMIN offset"); } }
namespace { namespace check_RC_CONFIG_BMAX { using lc_type=rcConfig; static_assert(__builtin_offsetof(lc_type, bmax)==36, "Check RC_CONFIG_BMAX offset"); } }
namespace { namespace check_TILE_MESH_M_CTX { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_ctx)==160, "Check TILE_MESH_M_CTX offset"); } }
namespace { namespace check_RC_CHUNKY_TRI_MESH_MAX_TRIS_PER_CHUNK { using lc_type=rcChunkyTriMesh; static_assert(__builtin_offsetof(lc_type, maxTrisPerChunk)==28, "Check RC_CHUNKY_TRI_MESH_MAX_TRIS_PER_CHUNK offset"); } }
namespace { namespace check_RC_CHUNKY_TRI_MESH_NODES { using lc_type=rcChunkyTriMesh; static_assert(__builtin_offsetof(lc_type, nodes)==0, "Check RC_CHUNKY_TRI_MESH_NODES offset"); } }
namespace { namespace check_RC_CHUNKY_TRI_MESH_NODE_N { using lc_type=rcChunkyTriMeshNode; static_assert(__builtin_offsetof(lc_type, n)==20, "Check RC_CHUNKY_TRI_MESH_NODE_N offset"); } }
namespace { namespace check_RC_CHUNKY_TRI_MESH_TRIS { using lc_type=rcChunkyTriMesh; static_assert(__builtin_offsetof(lc_type, tris)==16, "Check RC_CHUNKY_TRI_MESH_TRIS offset"); } }
namespace { namespace check_RC_CHUNKY_TRI_MESH_NODE_I { using lc_type=rcChunkyTriMeshNode; static_assert(__builtin_offsetof(lc_type, i)==16, "Check RC_CHUNKY_TRI_MESH_NODE_I offset"); } }
namespace { namespace check_CONVEX_VOLUME_VERTS { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check CONVEX_VOLUME_VERTS offset"); } }
namespace { namespace check_CONVEX_VOLUME_NVERTS { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, nverts)==152, "Check CONVEX_VOLUME_NVERTS offset"); } }
namespace { namespace check_CONVEX_VOLUME_HMIN { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, hmin)==144, "Check CONVEX_VOLUME_HMIN offset"); } }
namespace { namespace check_CONVEX_VOLUME_HMAX { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, hmax)==148, "Check CONVEX_VOLUME_HMAX offset"); } }
namespace { namespace check_CONVEX_VOLUME_AREA { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, area)==156, "Check CONVEX_VOLUME_AREA offset"); } }
namespace { namespace check_RC_CONTOUR_SET_NCONTS { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, nconts)==8, "Check RC_CONTOUR_SET_NCONTS offset"); } }
namespace { namespace check_RC_POLY_MESH_NVERTS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, nverts)==40, "Check RC_POLY_MESH_NVERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_NPOLYS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, npolys)==44, "Check RC_POLY_MESH_NPOLYS offset"); } }
namespace { namespace check_RC_POLY_MESH_AREAS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, areas)==32, "Check RC_POLY_MESH_AREAS offset"); } }
namespace { namespace check_RC_POLY_MESH_FLAGS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, flags)==24, "Check RC_POLY_MESH_FLAGS offset"); } }
namespace { namespace check_RC_POLY_MESH_VERTS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check RC_POLY_MESH_VERTS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_VERTS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check DT_NAV_MESH_CREATE_PARAMS_VERTS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_VERT_COUNT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, vertCount)==8, "Check DT_NAV_MESH_CREATE_PARAMS_VERT_COUNT offset"); } }
namespace { namespace check_RC_POLY_MESH_POLYS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, polys)==8, "Check RC_POLY_MESH_POLYS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_POLYS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, polys)==16, "Check DT_NAV_MESH_CREATE_PARAMS_POLYS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_POLY_AREAS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, polyAreas)==32, "Check DT_NAV_MESH_CREATE_PARAMS_POLY_AREAS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_POLY_FLAGS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, polyFlags)==24, "Check DT_NAV_MESH_CREATE_PARAMS_POLY_FLAGS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_POLY_COUNT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, polyCount)==40, "Check DT_NAV_MESH_CREATE_PARAMS_POLY_COUNT offset"); } }
namespace { namespace check_RC_POLY_MESH_NVP { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, nvp)==52, "Check RC_POLY_MESH_NVP offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_NVP { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, nvp)==44, "Check DT_NAV_MESH_CREATE_PARAMS_NVP offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_MESHES { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, meshes)==0, "Check RC_POLY_MESH_DETAIL_MESHES offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_DETAIL_MESHES { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, detailMeshes)==48, "Check DT_NAV_MESH_CREATE_PARAMS_DETAIL_MESHES offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_VERTS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, verts)==8, "Check RC_POLY_MESH_DETAIL_VERTS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_DETAIL_VERTS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, detailVerts)==56, "Check DT_NAV_MESH_CREATE_PARAMS_DETAIL_VERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_NVERTS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, nverts)==28, "Check RC_POLY_MESH_DETAIL_NVERTS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_DETAIL_VERTS_COUNT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, detailVertsCount)==64, "Check DT_NAV_MESH_CREATE_PARAMS_DETAIL_VERTS_COUNT offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_TRIS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, tris)==16, "Check RC_POLY_MESH_DETAIL_TRIS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_DETAIL_TRIS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, detailTris)==72, "Check DT_NAV_MESH_CREATE_PARAMS_DETAIL_TRIS offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_NTRIS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, ntris)==32, "Check RC_POLY_MESH_DETAIL_NTRIS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_DETAIL_TRI_COUNT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, detailTriCount)==80, "Check DT_NAV_MESH_CREATE_PARAMS_DETAIL_TRI_COUNT offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_VERTS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConVerts)==88, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_VERTS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_RAD { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConRad)==96, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_RAD offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_DIR { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConDir)==120, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_DIR offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_AREAS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConAreas)==112, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_AREAS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_FLAGS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConFlags)==104, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_FLAGS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_USER_ID { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConUserID)==128, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_USER_ID offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_COUNT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, offMeshConCount)==136, "Check DT_NAV_MESH_CREATE_PARAMS_OFF_MESH_CON_COUNT offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_WALKABLE_HEIGHT { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, walkableHeight)==180, "Check DT_NAV_MESH_CREATE_PARAMS_WALKABLE_HEIGHT offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_WALKABLE_RADIUS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, walkableRadius)==184, "Check DT_NAV_MESH_CREATE_PARAMS_WALKABLE_RADIUS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_WALKABLE_CLIMB { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, walkableClimb)==188, "Check DT_NAV_MESH_CREATE_PARAMS_WALKABLE_CLIMB offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_TILE_X { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, tileX)==144, "Check DT_NAV_MESH_CREATE_PARAMS_TILE_X offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_TILE_Y { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, tileY)==148, "Check DT_NAV_MESH_CREATE_PARAMS_TILE_Y offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_TILE_LAYER { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, tileLayer)==152, "Check DT_NAV_MESH_CREATE_PARAMS_TILE_LAYER offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_BMIN { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, bmin)==156, "Check DT_NAV_MESH_CREATE_PARAMS_BMIN offset"); } }
namespace { namespace check_RC_POLY_MESH_BMIN { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, bmin)==56, "Check RC_POLY_MESH_BMIN offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_BMAX { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, bmax)==168, "Check DT_NAV_MESH_CREATE_PARAMS_BMAX offset"); } }
namespace { namespace check_RC_POLY_MESH_BMAX { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, bmax)==68, "Check RC_POLY_MESH_BMAX offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_CS { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, cs)==192, "Check DT_NAV_MESH_CREATE_PARAMS_CS offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_CH { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, ch)==196, "Check DT_NAV_MESH_CREATE_PARAMS_CH offset"); } }
namespace { namespace check_DT_NAV_MESH_CREATE_PARAMS_BUILD_BV_TREE { using lc_type=dtNavMeshCreateParams; static_assert(__builtin_offsetof(lc_type, buildBvTree)==200, "Check DT_NAV_MESH_CREATE_PARAMS_BUILD_BV_TREE offset"); } }
namespace { namespace check_TILE_MESH_M_BMIN { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_Bmin)==316, "Check TILE_MESH_M_BMIN offset"); } }
namespace { namespace check_TILE_MESH_M_BMAX { using lc_type=TileMesh; static_assert(__builtin_offsetof(lc_type, m_Bmax)==328, "Check TILE_MESH_M_BMAX offset"); } }

static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");
static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value, "Rust allocation layout");
static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value && std::is_trivially_default_constructible<int>::value, "Rust allocation layout");

static_assert(sizeof(TileMesh)==344,"Rust TileMesh");
