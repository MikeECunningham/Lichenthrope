// ABI storage, native library calls and class dispatch for AI/input_geom.
// Game logic lives in ../src/ai/input_geom.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: input_geom.cpp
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
#include <ctype.h>
#include <string.h>
#include <algorithm>
#include "Recast.h"
#include "input_geom.h"
#include "chunky_tri_mesh.h"
#include "mesh_loader_obj.h"
#include "DetourNavMesh.h"

#include <Logging/logdata.h>

using std::endl;
using std::string;

static_assert(sizeof(rcChunkyTriMeshNode) == 24 && sizeof(rcChunkyTriMesh) == 32, "Recast mesh layout changed");
extern "C" bool lich_nav_raycast(const rcChunkyTriMesh*,const float*,int,const float*,const float*,const float*,const float*,float*);

namespace { namespace check_INPUT_GEOM_M_CHUNKY_MESH { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_chunkyMesh)==0, "Check INPUT_GEOM_M_CHUNKY_MESH offset"); } }
namespace { namespace check_INPUT_GEOM_M_MESH { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_mesh)==8, "Check INPUT_GEOM_M_MESH offset"); } }
namespace { namespace check_INPUT_GEOM_M_BUILD_SETTINGS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_buildSettings)==40, "Check INPUT_GEOM_M_BUILD_SETTINGS offset"); } }
namespace { namespace check_INPUT_GEOM_M_HAS_BUILD_SETTINGS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_hasBuildSettings)==124, "Check INPUT_GEOM_M_HAS_BUILD_SETTINGS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_COUNT { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConCount)==18560, "Check INPUT_GEOM_M_OFF_MESH_CON_COUNT offset"); } }
namespace { namespace check_INPUT_GEOM_M_VOLUMES { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_volumes)==18564, "Check INPUT_GEOM_M_VOLUMES offset"); } }
namespace { namespace check_INPUT_GEOM_M_VOLUME_COUNT { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_volumeCount)==59524, "Check INPUT_GEOM_M_VOLUME_COUNT offset"); } }
namespace { namespace check_INPUT_GEOM_M_MESH_B_MIN { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_meshBMin)==16, "Check INPUT_GEOM_M_MESH_B_MIN offset"); } }
namespace { namespace check_INPUT_GEOM_M_MESH_B_MAX { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_meshBMax)==28, "Check INPUT_GEOM_M_MESH_B_MAX offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_VERTS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConVerts)==128, "Check INPUT_GEOM_M_OFF_MESH_CON_VERTS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_RADS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConRads)==12416, "Check INPUT_GEOM_M_OFF_MESH_CON_RADS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_DIRS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConDirs)==14464, "Check INPUT_GEOM_M_OFF_MESH_CON_DIRS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_AREAS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConAreas)==14976, "Check INPUT_GEOM_M_OFF_MESH_CON_AREAS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_FLAGS { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConFlags)==15488, "Check INPUT_GEOM_M_OFF_MESH_CON_FLAGS offset"); } }
namespace { namespace check_INPUT_GEOM_M_OFF_MESH_CON_ID { using lc_type=InputGeom; static_assert(__builtin_offsetof(lc_type, m_offMeshConId)==16512, "Check INPUT_GEOM_M_OFF_MESH_CON_ID offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_CONVEX_VOLUME_VERTS { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check CONVEX_VOLUME_VERTS offset"); } }
namespace { namespace check_CONVEX_VOLUME_HMIN { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, hmin)==144, "Check CONVEX_VOLUME_HMIN offset"); } }
namespace { namespace check_CONVEX_VOLUME_HMAX { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, hmax)==148, "Check CONVEX_VOLUME_HMAX offset"); } }
namespace { namespace check_CONVEX_VOLUME_NVERTS { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, nverts)==152, "Check CONVEX_VOLUME_NVERTS offset"); } }
namespace { namespace check_CONVEX_VOLUME_AREA { using lc_type=ConvexVolume; static_assert(__builtin_offsetof(lc_type, area)==156, "Check CONVEX_VOLUME_AREA offset"); } }
static_assert(sizeof(rcMeshLoaderObj)==72, "Check rc_mesh_loader_obj delete");
static_assert(sizeof(rcMeshLoaderObj)==72 && alignof(rcMeshLoaderObj)<=alignof(long double), "Check rcMeshLoaderObj allocation");

static_assert(std::is_trivially_default_constructible<ConvexVolume>::value, "Rust static storage lifetime");

static_assert(__builtin_offsetof(rcMeshLoaderObj, m_verts) == 40 && sizeof(((rcMeshLoaderObj*)nullptr)->m_verts) == 8, "Check RC_MESH_LOADER_OBJ_M_VERTS view");
static_assert(__builtin_offsetof(rcMeshLoaderObj, m_tris) == 48 && sizeof(((rcMeshLoaderObj*)nullptr)->m_tris) == 8, "Check RC_MESH_LOADER_OBJ_M_TRIS view");
static_assert(__builtin_offsetof(rcMeshLoaderObj, m_vertCount) == 64 && sizeof(((rcMeshLoaderObj*)nullptr)->m_vertCount) == 4, "Check RC_MESH_LOADER_OBJ_M_VERT_COUNT view");
static_assert(__builtin_offsetof(rcMeshLoaderObj, m_triCount) == 68 && sizeof(((rcMeshLoaderObj*)nullptr)->m_triCount) == 4, "Check RC_MESH_LOADER_OBJ_M_TRI_COUNT view");
static_assert(__builtin_offsetof(BuildSettings, navMeshBMin) == 56 &&
              __builtin_offsetof(BuildSettings, navMeshBMax) == 68,
              "Rust navigation build bounds");

static_assert(sizeof(ConvexVolume)==160 && std::is_trivially_copyable<ConvexVolume>::value &&
    offsetof(rcChunkyTriMesh,nodes)==0 && offsetof(rcChunkyTriMesh,tris)==16, "Recast source data");
