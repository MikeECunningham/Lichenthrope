// ABI storage, native library calls and class dispatch for AI/tilemeshtestertool.
// Game logic lives in ../src/ai/tilemeshtestertool.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: tilemeshtestertool.cpp
//      Developer: External
//         Author:
//    Description: This is a utility file from the Recast project which has been
//                 extracted and modified by Wolfire Games LLC
//        License: Read below
//-----------------------------------------------------------------------------

//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//

#define _USE_MATH_DEFINES
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "Recast.h"
#include "DetourNavMesh.h"
#include "DetourNavMeshBuilder.h"
#include "DetourCommon.h"

#include "tilemeshtestertool.h"

#ifdef WIN32
#define snprintf _snprintf
#endif

// Uncomment this to dump all the requests in stdout.
#define DUMP_REQS

/*
// Returns a random number [0..1)
static float frand()
{
//	return ((float)(rand() & 0xffff)/(float)0xffff);
        return (float)rand()/(float)RAND_MAX;
}
*/




/*
static void getPolyCenter(dtNavMesh* navMesh, dtPolyRef ref, float* center)
{
        center[0] = 0;
        center[1] = 0;
        center[2] = 0;

        const dtMeshTile* tile = 0;
        const dtPoly* poly = 0;
        dtStatus status = navMesh->getTileAndPolyByRef(ref, &tile, &poly);
        if (dtStatusFailed(status))
                return;

        for (int i = 0; i < (int)poly->vertCount; ++i)
        {
                const float* v = &tile->verts[poly->verts[i]*3];
                center[0] += v[0];
                center[1] += v[1];
                center[2] += v[2];
        }
        const float s = 1.0f / poly->vertCount;
        center[0] *= s;
        center[1] *= s;
        center[2] *= s;
}
*/

namespace { namespace check_TILE_MESH_TESTER_TOOL_M_SAMPLE { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_sample)==8, "Check TILE_MESH_TESTER_TOOL_M_SAMPLE offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NAV_MESH { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_navMesh)==16, "Check TILE_MESH_TESTER_TOOL_M_NAV_MESH offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NAV_QUERY { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_navQuery)==24, "Check TILE_MESH_TESTER_TOOL_M_NAV_QUERY offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_pathFindStatus)==292, "Check TILE_MESH_TESTER_TOOL_M_PATH_FIND_STATUS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_TOOL_MODE { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_toolMode)==296, "Check TILE_MESH_TESTER_TOOL_M_TOOL_MODE offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_START_REF { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_startRef)==300, "Check TILE_MESH_TESTER_TOOL_M_START_REF offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_END_REF { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_endRef)==304, "Check TILE_MESH_TESTER_TOOL_M_END_REF offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NPOLYS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_npolys)==2356, "Check TILE_MESH_TESTER_TOOL_M_NPOLYS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_nstraightPath)==6712, "Check TILE_MESH_TESTER_TOOL_M_NSTRAIGHT_PATH offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_nsmoothPath)==31304, "Check TILE_MESH_TESTER_TOOL_M_NSMOOTH_PATH offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NRAND_POINTS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_nrandPoints)==32124, "Check TILE_MESH_TESTER_TOOL_M_NRAND_POINTS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_RAND_POINTS_IN_CIRCLE { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_randPointsInCircle)==32128, "Check TILE_MESH_TESTER_TOOL_M_RAND_POINTS_IN_CIRCLE offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_HIT_RESULT { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_hitResult)==32180, "Check TILE_MESH_TESTER_TOOL_M_HIT_RESULT offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_distanceToWall)==32184, "Check TILE_MESH_TESTER_TOOL_M_DISTANCE_TO_WALL offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_SPOS_SET { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_sposSet)==32196, "Check TILE_MESH_TESTER_TOOL_M_SPOS_SET offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_EPOS_SET { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_eposSet)==32197, "Check TILE_MESH_TESTER_TOOL_M_EPOS_SET offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_pathIterNum)==32200, "Check TILE_MESH_TESTER_TOOL_M_PATH_ITER_NUM offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STEER_POINT_COUNT { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_steerPointCount)==33400, "Check TILE_MESH_TESTER_TOOL_M_STEER_POINT_COUNT offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_FILTER { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_filter)==32, "Check TILE_MESH_TESTER_TOOL_M_FILTER offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_POLY_PICK_EXT { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_polyPickExt)==6716, "Check TILE_MESH_TESTER_TOOL_M_POLY_PICK_EXT offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_neighbourhoodRadius)==32188, "Check TILE_MESH_TESTER_TOOL_M_NEIGHBOURHOOD_RADIUS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_RANDOM_RADIUS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_randomRadius)==32192, "Check TILE_MESH_TESTER_TOOL_M_RANDOM_RADIUS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_SPOS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_spos)==32132, "Check TILE_MESH_TESTER_TOOL_M_SPOS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_EPOS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_epos)==32144, "Check TILE_MESH_TESTER_TOOL_M_EPOS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_POLYS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_polys)==308, "Check TILE_MESH_TESTER_TOOL_M_POLYS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_pathIterPolyCount)==33228, "Check TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLY_COUNT offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_pathIterPolys)==32204, "Check TILE_MESH_TESTER_TOOL_M_PATH_ITER_POLYS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_ITER_POS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_iterPos)==33244, "Check TILE_MESH_TESTER_TOOL_M_ITER_POS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_TARGET_POS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_targetPos)==33268, "Check TILE_MESH_TESTER_TOOL_M_TARGET_POS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_smoothPath)==6728, "Check TILE_MESH_TESTER_TOOL_M_SMOOTH_PATH offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PREV_ITER_POS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_prevIterPos)==33232, "Check TILE_MESH_TESTER_TOOL_M_PREV_ITER_POS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STEER_POINTS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_steerPoints)==33280, "Check TILE_MESH_TESTER_TOOL_M_STEER_POINTS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STEER_POS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_steerPos)==33256, "Check TILE_MESH_TESTER_TOOL_M_STEER_POS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_straightPath)==2360, "Check TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_FLAGS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_straightPathFlags)==5432, "Check TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_FLAGS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_POLYS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_straightPathPolys)==5688, "Check TILE_MESH_TESTER_TOOL_M_STRAIGHT_PATH_POLYS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_HIT_POS { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_hitPos)==32156, "Check TILE_MESH_TESTER_TOOL_M_HIT_POS offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_HIT_NORMAL { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_hitNormal)==32168, "Check TILE_MESH_TESTER_TOOL_M_HIT_NORMAL offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_PARENT { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_parent)==1332, "Check TILE_MESH_TESTER_TOOL_M_PARENT offset"); } }
namespace { namespace check_TILE_MESH_TESTER_TOOL_M_QUERY_POLY { using lc_type=TileMeshTesterTool; static_assert(__builtin_offsetof(lc_type, m_queryPoly)==31308, "Check TILE_MESH_TESTER_TOOL_M_QUERY_POLY offset"); } }

static_assert(sizeof(dtQueryFilter)==260 && offsetof(dtQueryFilter,m_areaCost)==0 &&
              offsetof(dtQueryFilter,m_includeFlags)==256 && offsetof(dtQueryFilter,m_excludeFlags)==258,
              "Review Rust inspector filter");

#include "method.h"
using LichField = lich_method::Field;

LICH_SLOT(tools, sample_get_nav_mesh, Sample, &Sample::getNavMesh, LichField::address);

LICH_SLOT(tools, sample_get_nav_mesh_query, Sample, &Sample::getNavMeshQuery, LichField::address);

LICH_SLOT(tools, sample_get_agent_radius, Sample, &Sample::getAgentRadius, LichField::scalar);

LICH_SLOT(tools, sample_get_agent_height, Sample, &Sample::getAgentHeight, LichField::scalar);

static_assert(TOOL_NAVMESH_TESTER==4 && sizeof(dtQueryFilter)==260,"navmesh tool");

static_assert(sizeof(TileMeshTesterTool)==33408,"Rust TileMeshTesterTool");
